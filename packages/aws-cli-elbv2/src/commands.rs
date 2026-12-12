use crate::elbv2::describe_listeners::{DescribeListeners, describe_listeners};
use crate::elbv2::{
    describe_load_balancers::{DescribeLoadBalancers, describe_load_balancers},
    describe_target_groups::{DescribeTargetGroups, describe_target_groups},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum Elbv2Commands {
    DescribeLoadBalancers(DescribeLoadBalancers),
    DescribeTargetGroups(DescribeTargetGroups),
    DescribeListeners(DescribeListeners),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Elbv2 {
        #[command(subcommand)]
        command: Elbv2Commands,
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
                Commands::Elbv2 { command } => match command {
                    Elbv2Commands::DescribeLoadBalancers(cfg) => run_json_command!(
                        "elasticloadbalancing",
                        base_opts,
                        aws_sdk_elasticloadbalancingv2::Client,
                        cfg,
                        describe_load_balancers
                    ),
                    Elbv2Commands::DescribeTargetGroups(cfg) => run_json_command!(
                        "elasticloadbalancing",
                        base_opts,
                        aws_sdk_elasticloadbalancingv2::Client,
                        cfg,
                        describe_target_groups
                    ),
                    Elbv2Commands::DescribeListeners(cfg) => run_json_command!(
                        "elasticloadbalancing",
                        base_opts,
                        aws_sdk_elasticloadbalancingv2::Client,
                        cfg,
                        describe_listeners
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
