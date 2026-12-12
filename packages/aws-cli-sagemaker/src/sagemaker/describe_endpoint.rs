use anyhow::{Error, Result};
use aws_sdk_sagemaker::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct DescribeEndpoint {
    #[arg(long)]
    pub endpoint_name: String,
}

pub(crate) async fn describe_endpoint(
    client: &Client,
    args: DescribeEndpoint,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeEndpoint` operation to AWS SDK");
    let resp = client
        .describe_endpoint()
        .endpoint_name(args.endpoint_name)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "endpointName": resp.endpoint_name(),
        "endpointArn": resp.endpoint_arn(),
        "endpointConfigName": resp.endpoint_config_name(),
        "endpointStatus": resp.endpoint_status().map(|s| s.as_str()),
        "creationTime": resp.creation_time().map(|t| t.secs()),
        "lastModifiedTime": resp.last_modified_time().map(|t| t.secs()),
    }))
}
