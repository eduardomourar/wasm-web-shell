use crate::apigatewayv2::get_api::{GetApi, get_api};
use crate::apigatewayv2::get_apis::{GetApis, get_apis};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum Apigatewayv2Commands {
    GetApi(GetApi),
    GetApis(GetApis),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Apigatewayv2 {
        #[command(subcommand)]
        command: Apigatewayv2Commands,
    },
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    base_opts: BaseOpts,

    #[command(subcommand)]
    command: Commands,
}

macro_rules! run_json_command {
    ($service_id:expr, $base_opts:expr, $client_type:ty, $cfg:expr, $handler:expr) => {{
        let config =
            crate::config::build_config(Some($service_id.to_string()), $base_opts.clone()).await?;
        let client = <$client_type>::new(&config);
        match $handler(&client, $cfg).await {
            Ok(value) => println!("{}", serde_json::to_string_pretty(&value)?),
            Err(err) => eprintln!("{:?}", err),
        }
    }};
}

pub(crate) async fn run() -> Result<(), Error> {
    match Cli::try_parse() {
        Ok(options) => {
            let base_opts = options.base_opts;
            common_aws_cli::logger::set_level(base_opts.verbose)?;
            match options.command.clone() {
                Commands::Apigatewayv2 { command } => match command {
                    Apigatewayv2Commands::GetApi(cfg) => run_json_command!(
                        "apigatewayv2",
                        base_opts,
                        aws_sdk_apigatewayv2::Client,
                        cfg,
                        get_api
                    ),
                    Apigatewayv2Commands::GetApis(cfg) => run_json_command!(
                        "apigatewayv2",
                        base_opts,
                        aws_sdk_apigatewayv2::Client,
                        cfg,
                        get_apis
                    ),
                },
            };
        }
        Err(err) => {
            err.print().unwrap();
        }
    };
    Ok(())
}
