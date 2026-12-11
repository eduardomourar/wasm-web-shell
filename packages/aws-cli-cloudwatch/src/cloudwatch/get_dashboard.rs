use anyhow::{Error, Result};
use aws_sdk_cloudwatch::Client;
use clap::Args;

/// Arguments for `cloudwatch get-dashboard`.
#[derive(Debug, Clone, Args)]
pub struct GetDashboard {
    /// The name of the dashboard to be described.
    #[arg(long)]
    pub dashboard_name: String,
}

/// Execute `cloudwatch get-dashboard`.
pub(crate) async fn get_dashboard(
    client: &Client,
    args: GetDashboard,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetDashboard` operation to AWS SDK");
    let mut req = client.get_dashboard();
    req = req.dashboard_name(&args.dashboard_name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "dashboardArn": resp.dashboard_arn(),
    "dashboardBody": resp.dashboard_body(),
    "dashboardName": resp.dashboard_name(),
    }))
}
