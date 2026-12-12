use crate::dsql::{
    get_cluster::{GetCluster, get_cluster},
    list_clusters::{ListClusters, list_clusters},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum DsqlCommands {
    ListClusters(ListClusters),
    GetCluster(GetCluster),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Dsql {
        #[command(subcommand)]
        command: DsqlCommands,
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
                Commands::Dsql { command } => match command {
                    DsqlCommands::ListClusters(cfg) => run_json_command!(
                        "dsql",
                        base_opts,
                        aws_sdk_dsql::Client,
                        cfg,
                        list_clusters
                    ),
                    DsqlCommands::GetCluster(cfg) => {
                        run_json_command!("dsql", base_opts, aws_sdk_dsql::Client, cfg, get_cluster)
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
