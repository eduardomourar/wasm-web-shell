use crate::ssm::get_parameter::{GetParameter, get_parameter};
use crate::ssm::{
    get_parameters_by_path::{GetParametersByPath, get_parameters_by_path},
    list_public_parameters::{ListPublicParameters, list_public_parameters},
};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum SsmCommands {
    GetParametersByPath(GetParametersByPath),
    ListPublicParameters(ListPublicParameters),
    GetParameter(GetParameter),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Ssm {
        #[command(subcommand)]
        command: SsmCommands,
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
            aws_cli_common::logger::set_level(base_opts.verbose)?;
            match options.command.clone() {
                Commands::Ssm { command } => match command {
                    SsmCommands::ListPublicParameters(cfg) => run_json_command!(
                        "ssm",
                        base_opts,
                        aws_sdk_ssm::Client,
                        cfg,
                        list_public_parameters
                    ),
                    SsmCommands::GetParametersByPath(cfg) => run_json_command!(
                        "ssm",
                        base_opts,
                        aws_sdk_ssm::Client,
                        cfg,
                        get_parameters_by_path
                    ),
                    SsmCommands::GetParameter(cfg) => {
                        run_json_command!("ssm", base_opts, aws_sdk_ssm::Client, cfg, get_parameter)
                    }
                },
            };
        }
        Err(err) => {
            err.print().unwrap();
        }
    };
    Ok(())
}
