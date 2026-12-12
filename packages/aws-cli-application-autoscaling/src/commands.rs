use crate::application_autoscaling::{
    describe_scalable_targets::{DescribeScalableTargets, describe_scalable_targets},
    describe_scaling_policies::{DescribeScalingPolicies, describe_scaling_policies},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum ApplicationAutoscalingCommands {
    DescribeScalableTargets(DescribeScalableTargets),
    DescribeScalingPolicies(DescribeScalingPolicies),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    ApplicationAutoscaling {
        #[command(subcommand)]
        command: ApplicationAutoscalingCommands,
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
                Commands::ApplicationAutoscaling { command } => match command {
                    ApplicationAutoscalingCommands::DescribeScalableTargets(cfg) => {
                        run_json_command!(
                            "application-autoscaling",
                            base_opts,
                            aws_sdk_applicationautoscaling::Client,
                            cfg,
                            describe_scalable_targets
                        )
                    }
                    ApplicationAutoscalingCommands::DescribeScalingPolicies(cfg) => {
                        run_json_command!(
                            "application-autoscaling",
                            base_opts,
                            aws_sdk_applicationautoscaling::Client,
                            cfg,
                            describe_scaling_policies
                        )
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
