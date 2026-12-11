use anyhow::{Error, Result};
use aws_sdk_cloudwatchlogs::Client;
use clap::Args;

/// Arguments for `logs describe-log-streams`.
#[derive(Debug, Clone, Args)]
pub struct DescribeLogStreams {
    /// If the value is true, results are returned in descending order. If the value ...
    #[arg(long)]
    pub descending: Option<bool>,
    /// The maximum number of items returned. If you don't specify a value, the defau...
    #[arg(long)]
    pub limit: Option<i32>,
    /// Specify either the name or ARN of the log group to view. If the log group is ...
    #[arg(long)]
    pub log_group_identifier: Option<String>,
    /// The name of the log group.
    #[arg(long)]
    pub log_group_name: Option<String>,
    /// The prefix to match.
    #[arg(long)]
    pub log_stream_name_prefix: Option<String>,
    /// The token for the next set of items to return. (You received this token from ...
    #[arg(long)]
    pub next_token: Option<String>,
    /// If the value is <code>LogStreamName</code>, the results are ordered by log st...
    #[arg(long)]
    pub order_by: Option<String>,
}

/// Execute `logs describe-log-streams`.
pub(crate) async fn describe_log_streams(
    client: &Client,
    args: DescribeLogStreams,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeLogStreams` operation to AWS SDK");
    let mut req = client.describe_log_streams();
    if let Some(val) = args.descending {
        req = req.descending(val);
    }
    if let Some(val) = args.limit {
        req = req.limit(val);
    }
    if let Some(ref val) = args.log_group_identifier {
        req = req.log_group_identifier(val);
    }
    if let Some(ref val) = args.log_group_name {
        req = req.log_group_name(val);
    }
    if let Some(ref val) = args.log_stream_name_prefix {
        req = req.log_stream_name_prefix(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    if let Some(ref val) = args.order_by {
        req = req.order_by(val.as_str().into());
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "logStreams": resp.log_streams().iter().map(|v| serde_json::json!({
    "arn": v.arn(),
    "creationTime": v.creation_time(),
    "firstEventTimestamp": v.first_event_timestamp(),
    "lastEventTimestamp": v.last_event_timestamp(),
    "lastIngestionTime": v.last_ingestion_time(),
    "logStreamName": v.log_stream_name(),
    "uploadSequenceToken": v.upload_sequence_token(),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
