use crate::apigateway::get_rest_api::{GetRestApi, get_rest_api};
use crate::apigateway::get_rest_apis::{GetRestApis, get_rest_apis};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum ApigatewayCommands {
    GetRestApis(GetRestApis),
    GetRestApi(GetRestApi),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Apigateway {
        #[command(subcommand)]
        command: ApigatewayCommands,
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
                Commands::Apigateway { command } => match command {
                    ApigatewayCommands::GetRestApis(cfg) => run_json_command!(
                        "apigateway",
                        base_opts,
                        aws_sdk_apigateway::Client,
                        cfg,
                        get_rest_apis
                    ),
                    ApigatewayCommands::GetRestApi(cfg) => run_json_command!(
                        "apigateway",
                        base_opts,
                        aws_sdk_apigateway::Client,
                        cfg,
                        get_rest_api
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
