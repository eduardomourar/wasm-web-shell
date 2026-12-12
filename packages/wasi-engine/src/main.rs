mod custom_ca;
use custom_ca::CustomCaHooks;
use std::env;

use wasmtime::{
    Cache, Config, Engine, Store,
    component::{Component, Linker, ResourceTable},
};
use wasmtime_wasi::{
    FsPerms, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView, p2::bindings::Command,
};
use wasmtime_wasi_http::{WasiHttpCtx, WasiHttpCtxView, WasiHttpView};

pub struct Host {
    table: ResourceTable,

    ctx: WasiCtx,
    http: WasiHttpCtx,
    hooks: Option<CustomCaHooks>,
}

/// Host variables passed to the guest when `WASI_ENGINE_FORWARD_AWS_ENV` is set.
const FORWARDED_AWS_ENV: [&str; 8] = [
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "AWS_REGION",
    "AWS_DEFAULT_REGION",
    "AWS_ENDPOINT_URL",
    "AWS_DISABLE_HOST_PREFIX_INJECTION",
    "AWS_EC2_METADATA_DISABLED",
];

impl WasiView for Host {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.ctx,
            table: &mut self.table,
        }
    }
}

impl WasiHttpView for Host {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        WasiHttpCtxView {
            ctx: &mut self.http,
            table: &mut self.table,
            hooks: match self.hooks.as_mut() {
                Some(hooks) => hooks,
                None => Default::default(),
            },
        }
    }
}

#[tokio::main]
async fn main() {
    match run().await {
        Ok(_) => {}
        Err(err) => {
            eprintln!("{:?}", err);
            std::process::exit(1);
        }
    };
}

/// Every AWS service, each its own component, keyed by the first CLI
/// argument (e.g. `s3` in `aws s3 ls`). `s3api` shares the `s3` component
/// (one SDK client). Keep in sync with `SERVICE_COMPONENTS` in `build.rs`.
const SERVICES: [&str; 44] = [
    "acm",
    "apigateway",
    "apigatewayv2",
    "appconfig",
    "application-autoscaling",
    "athena",
    "cloudformation",
    "cloudfront",
    "cloudtrail",
    "cloudwatch",
    "codebuild",
    "cognito-idp",
    "configservice",
    "dsql",
    "dynamodb",
    "ec2",
    "ecr",
    "ecs",
    "efs",
    "eks",
    "elasticache",
    "elbv2",
    "events",
    "glacier",
    "iam",
    "kinesis",
    "kms",
    "lambda",
    "logs",
    "opensearch",
    "payment-cryptography",
    "rds",
    "redshift",
    "route53",
    "s3",
    "sagemaker",
    "scheduler",
    "secretsmanager",
    "ses",
    "sns",
    "sqs",
    "ssm",
    "stepfunctions",
    "sts",
];

const VERSION: &str = "aws-cli-wasm 0.0.1";

/// No single component holds this listing anymore (each service is its own
/// component), so the top-level `--help`/`--version`/bare-`aws` cases are
/// handled directly here instead of being delegated to a guest.
fn print_help() {
    println!(
        "A WebAssembly-compiled AWS CLI.\n\n\
         Usage: aws [OPTIONS] <SERVICE> <SUBCOMMAND>...\n\n\
         Services:\n  {}, s3api\n\n\
         Run `aws <service> --help` for that service's subcommands.\n\n\
         Options:\n  -V, --version  Print version\n  -h, --help     Print help",
        SERVICES.join(", ")
    );
}

async fn run() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let wasi_args = [["aws".to_string()].as_slice(), &args[1..]].concat();
    let service = match args.get(1).map(String::as_str) {
        None | Some("--help") | Some("-h") | Some("help") => {
            print_help();
            return Ok(());
        }
        Some("--version") | Some("-V") => {
            println!("{VERSION}");
            return Ok(());
        }
        Some("s3api") => "s3",
        Some(other) if SERVICES.contains(&other) => other,
        other => {
            anyhow::bail!(
                "unknown or missing AWS service {other:?}; expected one of: {}, s3api",
                SERVICES.join(", ")
            );
        }
    };
    let component_stem = format!("aws_cli_{}_composed.wasm", service.replace('-', "_"));

    let table = ResourceTable::new();
    let http = WasiHttpCtx::new();
    let forward_env = env::var_os("WASI_ENGINE_FORWARD_AWS_ENV").is_some();
    let mut builder = WasiCtxBuilder::new();
    builder.inherit_stdio().env("RUST_BACKTRACE", "full");
    if forward_env {
        for name in FORWARDED_AWS_ENV {
            if let Ok(value) = env::var(name) {
                builder.env(name, &value);
            }
        }
    } else {
        builder
            .env("AWS_ACCESS_KEY_ID", "access_key_id")
            .env("AWS_SECRET_ACCESS_KEY", "secret_access_key");
    }
    let ctx = builder
        .args(&wasi_args)
        .preopened_dir("/tmp", "/tmp", FsPerms::ReadWrite)?
        .build();
    let hooks = match env::var_os("AWS_CA_BUNDLE").filter(|_| forward_env) {
        Some(path) => Some(CustomCaHooks::from_pem_file(path.as_ref())?),
        None => None,
    };
    let host = Host {
        table,
        ctx,
        http,
        hooks,
    };
    let mut config = Config::new();
    config.wasm_backtrace_details(wasmtime::WasmBacktraceDetails::Enable);
    // Each CLI invocation is a fresh process, and the composed component (28 AWS SDK
    // services) is expensive to compile with Cranelift. Without an on-disk compilation
    // cache, every single invocation recompiles it from scratch.
    config.cache(Some(Cache::from_file(None)?));

    let engine = Engine::new(&config)?;
    let mut linker = Linker::<Host>::new(&engine);
    wasmtime_wasi::p2::add_to_linker_async(&mut linker)?;
    wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker)?;

    let mut store = Store::new(&engine, host);

    let profile = if option_env!("CARGO_PROFILE").is_none() {
        "debug"
    } else {
        "release"
    };
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target")
        });
    let component_path = target_dir
        .join("composed")
        .join("wasm32-wasip2")
        .join(profile)
        .join(component_stem);
    let component = Component::from_file(&engine, component_path)?;

    let command = Command::instantiate_async(&mut store, &component, &linker).await?;
    command
        .wasi_cli_run()
        .call_run(&mut store)
        .await?
        .map_err(|e| anyhow::anyhow!("command returned with failing exit status {e:?}"))
}
