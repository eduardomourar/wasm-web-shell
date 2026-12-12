use anyhow::{Error, Result};
use aws_sdk_athena::Client;
use clap::Args;

/// Arguments for `athena get-work-group`.
#[derive(Debug, Clone, Args)]
pub struct GetWorkGroup {
    /// The name of the workgroup.
    #[arg(long)]
    pub work_group: String,
}

/// Execute `athena get-work-group`.
pub(crate) async fn get_work_group(
    client: &Client,
    args: GetWorkGroup,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetWorkGroup` operation to AWS SDK");
    let resp = client
        .get_work_group()
        .work_group(args.work_group)
        .send()
        .await?;
    let work_group = resp.work_group();
    Ok(serde_json::json!({
    "name": work_group.map(|v| v.name()),
    "state": work_group.and_then(|v| v.state()).map(|e| e.as_str()),
    "description": work_group.and_then(|v| v.description()),
    "creationTime": work_group.and_then(|v| v.creation_time()).map(|t| t.secs()),
    }))
}
