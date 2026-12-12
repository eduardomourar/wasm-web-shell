use crate::elasticache::describe_cache_clusters::{DescribeCacheClusters, describe_cache_clusters};
use crate::elasticache::describe_replication_groups::{
    DescribeReplicationGroups, describe_replication_groups,
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum ElasticacheCommands {
    DescribeCacheClusters(DescribeCacheClusters),
    DescribeReplicationGroups(DescribeReplicationGroups),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Elasticache {
        #[command(subcommand)]
        command: ElasticacheCommands,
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
                Commands::Elasticache { command } => match command {
                    ElasticacheCommands::DescribeCacheClusters(cfg) => run_json_command!(
                        "elasticache",
                        base_opts,
                        aws_sdk_elasticache::Client,
                        cfg,
                        describe_cache_clusters
                    ),
                    ElasticacheCommands::DescribeReplicationGroups(cfg) => run_json_command!(
                        "elasticache",
                        base_opts,
                        aws_sdk_elasticache::Client,
                        cfg,
                        describe_replication_groups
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
