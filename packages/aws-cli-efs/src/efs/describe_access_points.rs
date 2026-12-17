use anyhow::{Error, Result};
use aws_sdk_efs::Client;
use clap::Args;

/// Arguments for `efs describe-access-points`.
#[derive(Debug, Clone, Args)]
pub struct DescribeAccessPoints {
    /// (Optional) Specifies an EFS access point to describe in the response; mutually
    #[arg(long)]
    pub access_point_id: Option<String>,
    /// (Optional) If you provide a <code>FileSystemId</code>, EFS returns all access
    #[arg(long)]
    pub file_system_id: Option<String>,
    /// (Optional) When retrieving all access points for a file system,
    #[arg(long)]
    pub max_results: Option<i32>,
    /// NextToken
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `efs describe-access-points`.
pub(crate) async fn describe_access_points(
    client: &Client,
    args: DescribeAccessPoints,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeAccessPoints` operation to AWS SDK");
    let mut req = client.describe_access_points();
    if let Some(ref val) = args.access_point_id {
        req = req.access_point_id(val);
    }
    if let Some(ref val) = args.file_system_id {
        req = req.file_system_id(val);
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "accessPoints": resp.access_points().iter().map(|v| serde_json::json!({
    "accessPointArn": v.access_point_arn(),
    "accessPointId": v.access_point_id(),
    "clientToken": v.client_token(),
    "fileSystemId": v.file_system_id(),
    "lifeCycleState": v.life_cycle_state().map(|e| e.as_str()),
    "name": v.name(),
    "ownerId": v.owner_id(),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
