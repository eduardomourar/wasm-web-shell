use anyhow::{Error, Result};
use aws_sdk_sagemaker::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct DescribeModel {
    #[arg(long)]
    pub model_name: String,
}

pub(crate) async fn describe_model(
    client: &Client,
    args: DescribeModel,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeModel` operation to AWS SDK");
    let resp = client
        .describe_model()
        .model_name(args.model_name)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "modelName": resp.model_name(),
        "modelArn": resp.model_arn(),
        "creationTime": resp.creation_time().map(|t| t.secs()),
        "executionRoleArn": resp.execution_role_arn(),
        "enableNetworkIsolation": resp.enable_network_isolation(),
    }))
}
