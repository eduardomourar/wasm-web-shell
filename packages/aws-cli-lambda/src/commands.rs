use crate::lambda::get_function::{GetFunction, get_function};
use crate::lambda::list_functions::{ListFunctions, list_functions};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum LambdaCommands {
    ListFunctions(ListFunctions),
    GetFunction(GetFunction),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Lambda {
        #[command(subcommand)]
        command: LambdaCommands,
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
                Commands::Lambda { command } => match command {
                    LambdaCommands::ListFunctions(cfg) => run_json_command!(
                        "lambda",
                        base_opts,
                        aws_sdk_lambda::Client,
                        cfg,
                        list_functions
                    ),
                    LambdaCommands::GetFunction(cfg) => run_json_command!(
                        "lambda",
                        base_opts,
                        aws_sdk_lambda::Client,
                        cfg,
                        get_function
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
