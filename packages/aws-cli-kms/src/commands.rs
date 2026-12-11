use crate::kms::describe_key::{DescribeKey, describe_key};
use crate::kms::list_keys::{ListKeys, list_keys};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum KmsCommands {
    ListKeys(ListKeys),
    DescribeKey(DescribeKey),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Kms {
        #[command(subcommand)]
        command: KmsCommands,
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
                Commands::Kms { command } => match command {
                    KmsCommands::ListKeys(cfg) => {
                        run_json_command!("kms", base_opts, aws_sdk_kms::Client, cfg, list_keys)
                    }
                    KmsCommands::DescribeKey(cfg) => {
                        run_json_command!("kms", base_opts, aws_sdk_kms::Client, cfg, describe_key)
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
