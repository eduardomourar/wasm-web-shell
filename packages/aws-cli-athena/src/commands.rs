use crate::athena::get_query_execution::{GetQueryExecution, get_query_execution};
use crate::athena::get_work_group::{GetWorkGroup, get_work_group};
use crate::athena::list_query_executions::{ListQueryExecutions, list_query_executions};
use crate::athena::list_work_groups::{ListWorkGroups, list_work_groups};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum AthenaCommands {
    ListWorkGroups(ListWorkGroups),
    GetWorkGroup(GetWorkGroup),
    ListQueryExecutions(ListQueryExecutions),
    GetQueryExecution(GetQueryExecution),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Athena {
        #[command(subcommand)]
        command: AthenaCommands,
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
                Commands::Athena { command } => match command {
                    AthenaCommands::ListWorkGroups(cfg) => run_json_command!(
                        "athena",
                        base_opts,
                        aws_sdk_athena::Client,
                        cfg,
                        list_work_groups
                    ),
                    AthenaCommands::GetWorkGroup(cfg) => run_json_command!(
                        "athena",
                        base_opts,
                        aws_sdk_athena::Client,
                        cfg,
                        get_work_group
                    ),
                    AthenaCommands::ListQueryExecutions(cfg) => run_json_command!(
                        "athena",
                        base_opts,
                        aws_sdk_athena::Client,
                        cfg,
                        list_query_executions
                    ),
                    AthenaCommands::GetQueryExecution(cfg) => run_json_command!(
                        "athena",
                        base_opts,
                        aws_sdk_athena::Client,
                        cfg,
                        get_query_execution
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
