use crate::ecs::describe_clusters::{DescribeClusters, describe_clusters};
use crate::ecs::describe_services::{DescribeServices, describe_services};
use crate::ecs::describe_tasks::{DescribeTasks, describe_tasks};
use crate::ecs::{
    list_clusters::{ListClusters, list_clusters},
    list_services::{ListServices, list_services},
    list_tasks::{ListTasks, list_tasks},
};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum EcsCommands {
    ListClusters(ListClusters),
    ListServices(ListServices),
    ListTasks(ListTasks),
    DescribeClusters(DescribeClusters),
    DescribeServices(DescribeServices),
    DescribeTasks(DescribeTasks),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Ecs {
        #[command(subcommand)]
        command: EcsCommands,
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
                Commands::Ecs { command } => match command {
                    EcsCommands::ListClusters(cfg) => {
                        run_json_command!("ecs", base_opts, aws_sdk_ecs::Client, cfg, list_clusters)
                    }
                    EcsCommands::ListServices(cfg) => {
                        run_json_command!("ecs", base_opts, aws_sdk_ecs::Client, cfg, list_services)
                    }
                    EcsCommands::ListTasks(cfg) => {
                        run_json_command!("ecs", base_opts, aws_sdk_ecs::Client, cfg, list_tasks)
                    }
                    EcsCommands::DescribeClusters(cfg) => run_json_command!(
                        "ecs",
                        base_opts,
                        aws_sdk_ecs::Client,
                        cfg,
                        describe_clusters
                    ),
                    EcsCommands::DescribeServices(cfg) => run_json_command!(
                        "ecs",
                        base_opts,
                        aws_sdk_ecs::Client,
                        cfg,
                        describe_services
                    ),
                    EcsCommands::DescribeTasks(cfg) => run_json_command!(
                        "ecs",
                        base_opts,
                        aws_sdk_ecs::Client,
                        cfg,
                        describe_tasks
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
