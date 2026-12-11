use crate::sqs::get_queue_attributes::{GetQueueAttributes, get_queue_attributes};
use crate::sqs::list_queues::{ListQueues, list_queues};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum SqsCommands {
    ListQueues(ListQueues),
    GetQueueAttributes(GetQueueAttributes),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Sqs {
        #[command(subcommand)]
        command: SqsCommands,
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
                Commands::Sqs { command } => match command {
                    SqsCommands::ListQueues(cfg) => {
                        run_json_command!("sqs", base_opts, aws_sdk_sqs::Client, cfg, list_queues)
                    }
                    SqsCommands::GetQueueAttributes(cfg) => run_json_command!(
                        "sqs",
                        base_opts,
                        aws_sdk_sqs::Client,
                        cfg,
                        get_queue_attributes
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
