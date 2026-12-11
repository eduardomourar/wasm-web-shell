use anyhow::{Error, Result};
use aws_sdk_cloudformation::Client;
use aws_sdk_cloudformation::types::StackStatus;
use clap::Args;

/// Arguments for `cloudformation list-stacks`.
#[derive(Debug, Clone, Args)]
pub struct ListStacks {
    /// Stack status to use as a filter.
    #[arg(long)]
    pub stack_status_filter: Option<Vec<String>>,
    /// A string that identifies the next page of stacks that you want to retrieve.
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `cloudformation list-stacks`.
pub(crate) async fn list_stacks(
    client: &Client,
    args: ListStacks,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListStacks` operation to AWS SDK");
    let mut req = client.list_stacks();
    if let Some(statuses) = args.stack_status_filter {
        let statuses = statuses
            .into_iter()
            .map(|s| StackStatus::from(s.as_str()))
            .collect::<Vec<_>>();
        req = req.set_stack_status_filter(Some(statuses));
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "stackSummaries": resp.stack_summaries().iter().map(|v| serde_json::json!({
    "stackId": v.stack_id(),
    "stackName": v.stack_name(),
    "templateDescription": v.template_description(),
    "creationTime": v.creation_time().map(|d| d.secs()),
    "lastUpdatedTime": v.last_updated_time().map(|d| d.secs()),
    "deletionTime": v.deletion_time().map(|d| d.secs()),
    "stackStatus": v.stack_status().map(|s| s.as_str()),
    "stackStatusReason": v.stack_status_reason(),
    "parentId": v.parent_id(),
    "rootId": v.root_id(),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
