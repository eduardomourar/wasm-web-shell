use crate::sagemaker::{
    describe_endpoint::{DescribeEndpoint, describe_endpoint},
    describe_model::{DescribeModel, describe_model},
    list_endpoints::{ListEndpoints, list_endpoints},
    list_models::{ListModels, list_models},
};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum SagemakerCommands {
    ListModels(ListModels),
    DescribeModel(DescribeModel),
    ListEndpoints(ListEndpoints),
    DescribeEndpoint(DescribeEndpoint),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Sagemaker {
        #[command(subcommand)]
        command: SagemakerCommands,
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
                Commands::Sagemaker { command } => match command {
                    SagemakerCommands::ListModels(cfg) => run_json_command!(
                        "sagemaker",
                        base_opts,
                        aws_sdk_sagemaker::Client,
                        cfg,
                        list_models
                    ),
                    SagemakerCommands::DescribeModel(cfg) => run_json_command!(
                        "sagemaker",
                        base_opts,
                        aws_sdk_sagemaker::Client,
                        cfg,
                        describe_model
                    ),
                    SagemakerCommands::ListEndpoints(cfg) => run_json_command!(
                        "sagemaker",
                        base_opts,
                        aws_sdk_sagemaker::Client,
                        cfg,
                        list_endpoints
                    ),
                    SagemakerCommands::DescribeEndpoint(cfg) => run_json_command!(
                        "sagemaker",
                        base_opts,
                        aws_sdk_sagemaker::Client,
                        cfg,
                        describe_endpoint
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
