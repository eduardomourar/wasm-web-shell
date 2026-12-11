use crate::sns::get_topic_attributes::{GetTopicAttributes, get_topic_attributes};
use crate::sns::{
    list_subscriptions::{ListSubscriptions, list_subscriptions},
    list_topics::{ListTopics, list_topics},
};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum SnsCommands {
    ListTopics(ListTopics),
    ListSubscriptions(ListSubscriptions),
    GetTopicAttributes(GetTopicAttributes),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Sns {
        #[command(subcommand)]
        command: SnsCommands,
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
                Commands::Sns { command } => match command {
                    SnsCommands::ListTopics(cfg) => {
                        run_json_command!("sns", base_opts, aws_sdk_sns::Client, cfg, list_topics)
                    }
                    SnsCommands::ListSubscriptions(cfg) => run_json_command!(
                        "sns",
                        base_opts,
                        aws_sdk_sns::Client,
                        cfg,
                        list_subscriptions
                    ),
                    SnsCommands::GetTopicAttributes(cfg) => run_json_command!(
                        "sns",
                        base_opts,
                        aws_sdk_sns::Client,
                        cfg,
                        get_topic_attributes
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
