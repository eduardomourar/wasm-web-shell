use anyhow::{Error, Result};
use aws_sdk_cloudwatch::Client;
use clap::Args;

/// Arguments for `cloudwatch list-dashboards`.
#[derive(Debug, Clone, Args)]
pub struct ListDashboards {
    /// If you specify this parameter, only the dashboards with names starting with the
    #[arg(long)]
    pub dashboard_name_prefix: Option<String>,
    /// The token returned by a previous call to indicate that there is more data
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `cloudwatch list-dashboards`.
pub(crate) async fn list_dashboards(
    client: &Client,
    args: ListDashboards,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListDashboards` operation to AWS SDK");
    let mut req = client.list_dashboards();
    if let Some(ref val) = args.dashboard_name_prefix {
        req = req.dashboard_name_prefix(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "dashboardEntries": resp.dashboard_entries().iter().map(|v| serde_json::json!({
    "dashboardArn": v.dashboard_arn(),
    "dashboardName": v.dashboard_name(),
    "lastModified": v.last_modified().map(|t| t.to_string()),
    "size": v.size(),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
