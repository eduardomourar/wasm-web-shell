use crate::cloudwatch::{
    describe_alarms::{DescribeAlarms, describe_alarms},
    list_metrics::{ListMetrics, list_metrics},
};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum CloudwatchCommands {
    ListMetrics(ListMetrics),
    DescribeAlarms(DescribeAlarms),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Cloudwatch {
        #[command(subcommand)]
        command: CloudwatchCommands,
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
                Commands::Cloudwatch { command } => match command {
                    CloudwatchCommands::ListMetrics(cfg) => run_json_command!(
                        "cloudwatch",
                        base_opts,
                        aws_sdk_cloudwatch::Client,
                        cfg,
                        list_metrics
                    ),
                    CloudwatchCommands::DescribeAlarms(cfg) => run_json_command!(
                        "cloudwatch",
                        base_opts,
                        aws_sdk_cloudwatch::Client,
                        cfg,
                        describe_alarms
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
