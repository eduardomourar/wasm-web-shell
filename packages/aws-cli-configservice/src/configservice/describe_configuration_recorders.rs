use anyhow::{Error, Result};
use aws_sdk_config::Client;
use clap::Args;

/// Arguments for `configservice describe-configuration-recorders`.
#[derive(Debug, Clone, Args)]
pub struct DescribeConfigurationRecorders {
    /// The Amazon Resource Name (ARN) of the configuration recorder that you want to...
    #[arg(long)]
    pub arn: Option<String>,
    /// A list of names of the configuration recorders that you want to specify.
    #[arg(long)]
    pub configuration_recorder_names: Option<Vec<String>>,
    /// For service-linked configuration recorders, you can use the service principal...
    #[arg(long)]
    pub service_principal: Option<String>,
}

/// Execute `configservice describe-configuration-recorders`.
pub(crate) async fn describe_configuration_recorders(
    client: &Client,
    args: DescribeConfigurationRecorders,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeConfigurationRecorders` operation to AWS SDK");
    let mut req = client.describe_configuration_recorders();
    if let Some(ref val) = args.arn {
        req = req.arn(val);
    }
    if let Some(val) = args.configuration_recorder_names {
        req = req.set_configuration_recorder_names(Some(val));
    }
    if let Some(ref val) = args.service_principal {
        req = req.service_principal(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "configurationRecorders": resp.configuration_recorders().iter().map(|v| serde_json::json!({
    "arn": v.arn(),
    "name": v.name(),
    "recordingScope": v.recording_scope().map(|e| e.as_str()),
    "roleArn": v.role_arn(),
    "servicePrincipal": v.service_principal(),
    })).collect::<Vec<_>>(),
    }))
}
