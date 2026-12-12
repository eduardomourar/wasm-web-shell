use anyhow::{Error, Result};
use aws_sdk_scheduler::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListSchedules {
    #[arg(long)]
    pub group_name: Option<String>,
    #[arg(long)]
    pub state: Option<String>,
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_schedules(
    client: &Client,
    args: ListSchedules,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListSchedules` operation to AWS SDK");
    let mut req = client.list_schedules();
    if let Some(val) = args.group_name {
        req = req.group_name(val);
    }
    if let Some(val) = args.state {
        req = req.state(val.as_str().into());
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "schedules": resp.schedules().iter().map(|v| serde_json::json!({
            "name": v.name(),
            "arn": v.arn(),
            "groupName": v.group_name(),
            "state": v.state().map(|s| s.as_str()),
            "creationDate": v.creation_date().map(|t| t.secs()),
            "lastModificationDate": v.last_modification_date().map(|t| t.secs()),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
