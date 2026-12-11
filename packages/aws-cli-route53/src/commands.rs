use crate::route53::get_hosted_zone::{GetHostedZone, get_hosted_zone};
use crate::route53::list_hosted_zones::{ListHostedZones, list_hosted_zones};
use anyhow::{Error, Result};
use aws_cli_common::BaseOpts;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Subcommand)]
enum Route53Commands {
    ListHostedZones(ListHostedZones),
    GetHostedZone(GetHostedZone),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Route53 {
        #[command(subcommand)]
        command: Route53Commands,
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
                Commands::Route53 { command } => match command {
                    Route53Commands::ListHostedZones(cfg) => run_json_command!(
                        "route53",
                        base_opts,
                        aws_sdk_route53::Client,
                        cfg,
                        list_hosted_zones
                    ),
                    Route53Commands::GetHostedZone(cfg) => run_json_command!(
                        "route53",
                        base_opts,
                        aws_sdk_route53::Client,
                        cfg,
                        get_hosted_zone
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
