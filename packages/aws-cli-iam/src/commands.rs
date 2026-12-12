use crate::iam::get_role::{GetRole, get_role};
use crate::iam::get_user::{GetUser, get_user};
use crate::iam::{
    list_policies::{ListPolicies, list_policies},
    list_roles::{ListRoles, list_roles},
    list_users::{ListUsers, list_users},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum IamCommands {
    ListUsers(ListUsers),
    ListRoles(ListRoles),
    ListPolicies(ListPolicies),
    GetRole(GetRole),
    GetUser(GetUser),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    Iam {
        #[command(subcommand)]
        command: IamCommands,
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
                Commands::Iam { command } => match command {
                    IamCommands::ListUsers(cfg) => {
                        run_json_command!("iam", base_opts, aws_sdk_iam::Client, cfg, list_users)
                    }
                    IamCommands::ListRoles(cfg) => {
                        run_json_command!("iam", base_opts, aws_sdk_iam::Client, cfg, list_roles)
                    }
                    IamCommands::ListPolicies(cfg) => {
                        run_json_command!("iam", base_opts, aws_sdk_iam::Client, cfg, list_policies)
                    }
                    IamCommands::GetRole(cfg) => {
                        run_json_command!("iam", base_opts, aws_sdk_iam::Client, cfg, get_role)
                    }
                    IamCommands::GetUser(cfg) => {
                        run_json_command!("iam", base_opts, aws_sdk_iam::Client, cfg, get_user)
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
