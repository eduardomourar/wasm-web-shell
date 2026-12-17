use crate::appconfig::{
    get_application::{GetApplication, get_application},
    list_applications::{ListApplications, list_applications},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum AppconfigCommands {
    ListApplications(ListApplications),
    GetApplication(GetApplication),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Appconfig {
        #[command(subcommand)]
        command: AppconfigCommands,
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
                Commands::Appconfig { command } => match command {
                    AppconfigCommands::ListApplications(cfg) => run_json_command!(
                        "appconfig",
                        base_opts,
                        aws_sdk_appconfig::Client,
                        cfg,
                        list_applications
                    ),
                    AppconfigCommands::GetApplication(cfg) => run_json_command!(
                        "appconfig",
                        base_opts,
                        aws_sdk_appconfig::Client,
                        cfg,
                        get_application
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
