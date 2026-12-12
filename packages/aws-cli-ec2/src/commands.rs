use crate::ec2::describe_images::{DescribeImages, describe_images};
use crate::ec2::describe_key_pairs::{DescribeKeyPairs, describe_key_pairs};
use crate::ec2::{
    describe_instances::{DescribeInstances, describe_instances},
    describe_security_groups::{DescribeSecurityGroups, describe_security_groups},
    describe_subnets::{DescribeSubnets, describe_subnets},
    describe_vpcs::{DescribeVpcs, describe_vpcs},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum Ec2Commands {
    DescribeInstances(DescribeInstances),
    DescribeVpcs(DescribeVpcs),
    DescribeSubnets(DescribeSubnets),
    DescribeSecurityGroups(DescribeSecurityGroups),
    DescribeImages(DescribeImages),
    DescribeKeyPairs(DescribeKeyPairs),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Ec2 {
        #[command(subcommand)]
        command: Ec2Commands,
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
                Commands::Ec2 { command } => match command {
                    Ec2Commands::DescribeInstances(cfg) => run_json_command!(
                        "ec2",
                        base_opts,
                        aws_sdk_ec2::Client,
                        cfg,
                        describe_instances
                    ),
                    Ec2Commands::DescribeVpcs(cfg) => {
                        run_json_command!("ec2", base_opts, aws_sdk_ec2::Client, cfg, describe_vpcs)
                    }
                    Ec2Commands::DescribeSubnets(cfg) => run_json_command!(
                        "ec2",
                        base_opts,
                        aws_sdk_ec2::Client,
                        cfg,
                        describe_subnets
                    ),
                    Ec2Commands::DescribeSecurityGroups(cfg) => run_json_command!(
                        "ec2",
                        base_opts,
                        aws_sdk_ec2::Client,
                        cfg,
                        describe_security_groups
                    ),
                    Ec2Commands::DescribeImages(cfg) => run_json_command!(
                        "ec2",
                        base_opts,
                        aws_sdk_ec2::Client,
                        cfg,
                        describe_images
                    ),
                    Ec2Commands::DescribeKeyPairs(cfg) => run_json_command!(
                        "ec2",
                        base_opts,
                        aws_sdk_ec2::Client,
                        cfg,
                        describe_key_pairs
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
