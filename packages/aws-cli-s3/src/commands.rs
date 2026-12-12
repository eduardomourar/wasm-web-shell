use crate::s3::{
    cp::{Cp, cp},
    ls::{Ls, ls},
    mv::{Mv, mv},
    rm::{Rm, rm},
};
use crate::s3api::{
    get_object::{GetObject, get_object},
    head_object::{HeadObject, head_object},
    list_buckets::{ListBuckets, list_buckets},
    list_objects::{ListObjects, list_objects},
};
use anyhow::{Error, Result};
use clap::{Parser, Subcommand};
use common_aws_cli::BaseOpts;

#[derive(Debug, Clone, Subcommand)]
enum S3Commands {
    Cp(Cp),
    Ls(Ls),
    Mv(Mv),
    Rm(Rm),
}

#[derive(Debug, Clone, Subcommand)]
enum S3apiCommands {
    GetObject(GetObject),
    HeadObject(HeadObject),
    ListBuckets(ListBuckets),
    ListObjects(ListObjects),
}

#[derive(Debug, Clone, Subcommand)]
enum Commands {
    S3 {
        #[command(subcommand)]
        command: S3Commands,
    },
    S3api {
        #[command(subcommand)]
        command: S3apiCommands,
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
                Commands::S3 { command } => {
                    let config =
                        crate::config::build_config(Some("s3".to_string()), base_opts.clone())
                            .await?;
                    let client = aws_sdk_s3::Client::new(&config);
                    match command {
                        S3Commands::Cp(cfg) => {
                            if let Err(e) = cp(&client, cfg).await {
                                eprintln!("{:?}", e);
                            }
                        }
                        S3Commands::Ls(cfg) => {
                            if let Err(e) = ls(&client, cfg).await {
                                eprintln!("{:?}", e);
                            }
                        }
                        S3Commands::Mv(cfg) => {
                            if let Err(e) = mv(&client, cfg).await {
                                eprintln!("{:?}", e);
                            }
                        }
                        S3Commands::Rm(cfg) => {
                            if let Err(e) = rm(&client, cfg).await {
                                eprintln!("{:?}", e);
                            }
                        }
                    }
                }
                Commands::S3api { command } => {
                    let config =
                        crate::config::build_config(Some("s3".to_string()), base_opts.clone())
                            .await?;
                    let client = aws_sdk_s3::Client::new(&config);
                    match command {
                        S3apiCommands::GetObject(cfg) => match get_object(&client, cfg).await {
                            Ok(Some(data)) => println!("{}", std::str::from_utf8(&data)?),
                            Ok(None) => {}
                            Err(e) => eprintln!("{:?}", e),
                        },
                        S3apiCommands::HeadObject(cfg) => {
                            run_json_command!("s3", base_opts, aws_sdk_s3::Client, cfg, head_object)
                        }
                        S3apiCommands::ListBuckets(cfg) => run_json_command!(
                            "s3",
                            base_opts,
                            aws_sdk_s3::Client,
                            cfg,
                            list_buckets
                        ),
                        S3apiCommands::ListObjects(cfg) => run_json_command!(
                            "s3",
                            base_opts,
                            aws_sdk_s3::Client,
                            cfg,
                            list_objects
                        ),
                    }
                }
            };
        }
        Err(err) => {
            err.print().unwrap();
        }
    };
    Ok(())
}
