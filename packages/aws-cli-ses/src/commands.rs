use crate::ses::{
    get_identity_verification_attributes::{
        GetIdentityVerificationAttributes, get_identity_verification_attributes,
    },
    list_identities::{ListIdentities, list_identities},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum SesCommands {
    ListIdentities(ListIdentities),
    GetIdentityVerificationAttributes(GetIdentityVerificationAttributes),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Ses {
        #[command(subcommand)]
        command: SesCommands,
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
                Commands::Ses { command } => match command {
                    SesCommands::ListIdentities(cfg) => run_json_command!(
                        "ses",
                        base_opts,
                        aws_sdk_ses::Client,
                        cfg,
                        list_identities
                    ),
                    SesCommands::GetIdentityVerificationAttributes(cfg) => run_json_command!(
                        "ses",
                        base_opts,
                        aws_sdk_ses::Client,
                        cfg,
                        get_identity_verification_attributes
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
