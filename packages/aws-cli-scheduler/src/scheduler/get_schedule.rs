use anyhow::{Error, Result};
use aws_sdk_scheduler::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct GetSchedule {
    #[arg(long)]
    pub name: String,
    #[arg(long)]
    pub group_name: Option<String>,
}

pub(crate) async fn get_schedule(
    client: &Client,
    args: GetSchedule,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetSchedule` operation to AWS SDK");
    let resp = client
        .get_schedule()
        .name(args.name)
        .set_group_name(args.group_name)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "name": resp.name(),
        "arn": resp.arn(),
        "groupName": resp.group_name(),
        "state": resp.state().map(|s| s.as_str()),
        "scheduleExpression": resp.schedule_expression(),
        "description": resp.description(),
        "creationDate": resp.creation_date().map(|t| t.secs()),
        "lastModificationDate": resp.last_modification_date().map(|t| t.secs()),
    }))
}
