use anyhow::{Error, Result};
use aws_sdk_sagemaker::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListEndpoints {
    #[arg(long)]
    pub name_contains: Option<String>,
    #[arg(long)]
    pub status_equals: Option<String>,
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_endpoints(
    client: &Client,
    args: ListEndpoints,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListEndpoints` operation to AWS SDK");
    let mut req = client.list_endpoints();
    if let Some(ref val) = args.name_contains {
        req = req.name_contains(val);
    }
    if let Some(ref val) = args.status_equals {
        req = req.status_equals(aws_sdk_sagemaker::types::EndpointStatus::from(val.as_str()));
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "endpoints": resp.endpoints().iter().map(|v| serde_json::json!({
            "endpointName": v.endpoint_name(),
            "endpointArn": v.endpoint_arn(),
            "creationTime": v.creation_time().map(|t| t.secs()),
            "lastModifiedTime": v.last_modified_time().map(|t| t.secs()),
            "endpointStatus": v.endpoint_status().map(|s| s.as_str()),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
