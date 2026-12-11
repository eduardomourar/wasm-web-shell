use js_component_bindgen::{AsyncMode, InstantiationMode, TranspileOpts, transpile};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use wac_graph::{CompositionGraph, EncodeOptions, types::Package};

const BASE_WASI_IMPORTS: [&str; 23] = [
    "wasi:clocks/monotonic-clock#subscribe-duration",
    "wasi:clocks/monotonic-clock#subscribe-instant",
    "wasi:filesystem/types#[method]descriptor.advise",
    "wasi:filesystem/types#[method]descriptor.append-via-stream",
    "wasi:filesystem/types#[method]descriptor.create-directory-at",
    "wasi:filesystem/types#[method]descriptor.open-at",
    "wasi:filesystem/types#[method]descriptor.read-directory",
    "wasi:filesystem/types#[method]descriptor.read-directory-at",
    "wasi:filesystem/types#[method]descriptor.remove-directory-at",
    "wasi:filesystem/types#[method]descriptor.rename-at",
    "wasi:filesystem/types#[method]descriptor.set-size",
    "wasi:filesystem/types#[method]descriptor.stat",
    "wasi:filesystem/types#[method]descriptor.stat-at",
    "wasi:filesystem/types#[method]descriptor.symlink-at",
    "wasi:filesystem/types#[method]descriptor.unlink-file-at",
    "wasi:io/poll#poll",
    "wasi:io/poll#[method]pollable.block",
    "wasi:io/streams#[method]input-stream.blocking-read",
    "wasi:io/streams#[method]input-stream.blocking-skip",
    "wasi:io/streams#[method]output-stream.blocking-flush",
    "wasi:io/streams#[method]output-stream.blocking-write-and-flush",
    "wasi:io/streams#[method]output-stream.blocking-write-zeroes-and-flush",
    "wasi:io/streams#[method]output-stream.blocking-splice",
];

/// One component per AWS service. Each gets composed with `providers-adapter`
/// for native/wasmtime use and transpiled to its own directory for lazy
/// loading in the browser.
struct ServiceComponent {
    /// Cargo package name; the compiled artifact is this with `-` -> `_`.
    crate_name: &'static str,
    /// Subdirectory under `www/aws-cli/component/` for the browser transpile.
    browser_subdir: &'static str,
}

macro_rules! service {
    ($suffix:literal) => {
        ServiceComponent {
            crate_name: concat!("aws-cli-", $suffix),
            browser_subdir: $suffix,
        }
    };
}

const SERVICE_COMPONENTS: [ServiceComponent; 44] = [
    service!("acm"),
    service!("apigateway"),
    service!("apigatewayv2"),
    service!("appconfig"),
    service!("application-autoscaling"),
    service!("athena"),
    service!("cloudformation"),
    service!("cloudfront"),
    service!("cloudtrail"),
    service!("cloudwatch"),
    service!("codebuild"),
    service!("cognito-idp"),
    service!("configservice"),
    service!("dsql"),
    service!("dynamodb"),
    service!("ec2"),
    service!("ecr"),
    service!("ecs"),
    service!("efs"),
    service!("eks"),
    service!("elasticache"),
    service!("elbv2"),
    service!("events"),
    service!("glacier"),
    service!("iam"),
    service!("kinesis"),
    service!("kms"),
    service!("lambda"),
    service!("logs"),
    service!("opensearch"),
    service!("payment-cryptography"),
    service!("rds"),
    service!("redshift"),
    service!("route53"),
    service!("s3"),
    service!("sagemaker"),
    service!("scheduler"),
    service!("secretsmanager"),
    service!("ses"),
    service!("sns"),
    service!("sqs"),
    service!("ssm"),
    service!("stepfunctions"),
    service!("sts"),
];

fn is_running_in_github_actions() -> bool {
    std::env::var("GITHUB_ACTIONS").is_ok_and(|val| val == "true")
}

/// Compose `providers-adapter` into `target_path`, satisfying its
/// `component:providers-adapter/providers` import, for native/wasmtime
/// execution.
fn compose_with_providers(adapter_path: &Path, target_path: &Path, composed_path: &Path) {
    let mut graph = CompositionGraph::new();

    let package =
        Package::from_file("providers-adapter", None, adapter_path, graph.types_mut()).unwrap();
    let adapter_pkg = graph.register_package(package).unwrap();
    let package = Package::from_file("target", None, target_path, graph.types_mut()).unwrap();
    let target_pkg = graph.register_package(package).unwrap();

    let adapter = graph.instantiate(adapter_pkg);
    let target = graph.instantiate(target_pkg);

    let providers_export = graph
        .alias_instance_export(adapter, "component:providers-adapter/providers")
        .unwrap();
    graph
        .set_instantiation_argument(
            target,
            "component:providers-adapter/providers",
            providers_export,
        )
        .unwrap();

    let run_export = graph
        .alias_instance_export(target, "wasi:cli/run@0.2.12")
        .unwrap();
    graph.export(run_export, "wasi:cli/run@0.2.12").unwrap();

    let composed = graph.encode(EncodeOptions::default()).unwrap();
    fs::create_dir_all(composed_path.parent().unwrap()).unwrap();
    fs::write(composed_path, &composed).unwrap();
}

/// Transpile a component to JS/TS for the browser, satisfying
/// `component:providers-adapter/providers` imports externally (the caller
/// passes them in via `initialize()`'s import object instead of a composed
/// adapter).
fn transpile_for_browser(target_path: &Path, output_dir: &Path, profile: &str) {
    let mut imports = BASE_WASI_IMPORTS.map(|f| f.to_string()).to_vec();
    imports.push("component:providers-adapter/providers#provide-credentials".to_string());
    imports.push("component:providers-adapter/providers#provide-region".to_string());

    let opts = TranspileOpts {
        name: "aws".to_string(),
        no_typescript: false,
        instantiation_mode: Some(InstantiationMode::Async),
        async_mode: Some(AsyncMode::JavaScriptPromiseIntegration {
            imports,
            exports: vec!["wasi:cli/run#run".to_string()],
        }),
        nodejs_compat_disabled: true,
        base64_cutoff: 5000_usize,
        tla_compat: false,
        valid_lifting_optimization: false,
        tracing: profile == "debug",
        multi_memory: true,
        ..TranspileOpts::default()
    };

    let component = fs::read(target_path).unwrap();
    let transpiled = transpile(&component, opts)
        .map_err(|e| format!("{:?}", e))
        .unwrap();

    for (filename, contents) in transpiled.files.iter() {
        let outfile = output_dir.join(filename);
        fs::create_dir_all(outfile.parent().unwrap()).unwrap();
        let mut file = fs::File::create(outfile).unwrap();
        file.write_all(contents).unwrap();
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_PROFILE");
    println!("cargo:rerun-if-changed=build.rs");

    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target")
        });
    let profile = if option_env!("CARGO_PROFILE").is_none() {
        "debug"
    } else {
        "release"
    };

    let adapter_path = target_dir
        .join("wasm32-wasip2")
        .join(profile)
        .join("providers_adapter.wasm");
    println!("cargo:rerun-if-changed={:?}", adapter_path);

    for svc in SERVICE_COMPONENTS {
        let wasm_stem = svc.crate_name.replace('-', "_");
        let target_path = target_dir
            .join("wasm32-wasip2")
            .join(profile)
            .join(format!("{wasm_stem}.wasm"));
        let composed_path = target_dir
            .join("composed")
            .join("wasm32-wasip2")
            .join(profile)
            .join(format!("{wasm_stem}_composed.wasm"));

        compose_with_providers(&adapter_path, &target_path, &composed_path);

        let browser_out = PathBuf::from("../../www/aws-cli/component").join(svc.browser_subdir);
        transpile_for_browser(&target_path, &browser_out, profile);

        println!("cargo:rerun-if-changed={:?}", target_path);
    }

    let target_path = target_dir
        .join("wasm32-wasip2")
        .join(if is_running_in_github_actions() {
            "release"
        } else {
            profile
        })
        .join("coreutils.wasm");
    let imports = BASE_WASI_IMPORTS.map(|f| f.to_string()).to_vec();

    let opts = TranspileOpts {
        name: "coreutils".to_string(),
        no_typescript: false,
        instantiation_mode: Some(InstantiationMode::Async),
        async_mode: Some(AsyncMode::JavaScriptPromiseIntegration {
            imports,
            exports: vec!["wasi:cli/run#run".to_string()],
        }),
        nodejs_compat_disabled: true,
        base64_cutoff: 5000_usize,
        tla_compat: false,
        valid_lifting_optimization: false,
        tracing: profile == "debug",
        multi_memory: true,
        ..TranspileOpts::default()
    };

    let component = fs::read(&target_path).unwrap();
    let transpiled = transpile(&component, opts)
        .map_err(|e| format!("{:?}", e))
        .unwrap();

    for (filename, contents) in transpiled.files.iter() {
        let outfile = PathBuf::from("../../www/coreutils/component").join(filename);
        fs::create_dir_all(outfile.parent().unwrap()).unwrap();
        let mut file = fs::File::create(outfile).unwrap();
        file.write_all(contents).unwrap();
    }
    println!("cargo:rerun-if-changed={:?}", target_path);
}
