use anyhow::{Error, Result};
use aws_sdk_kinesis::Client;
use clap::Args;

/// Arguments for `kinesis list-streams`.
#[derive(Debug, Clone, Args)]
pub struct ListStreams {
    /// The name of the stream to start the list with.
    #[arg(long)]
    pub exclusive_start_stream_name: Option<String>,
    /// The maximum number of streams to list.
    #[arg(long)]
    pub limit: Option<i32>,
    /// Token to use to resume pagination.
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `kinesis list-streams`.
pub(crate) async fn list_streams(
    client: &Client,
    args: ListStreams,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListStreams` operation to AWS SDK");
    let mut req = client.list_streams();
    if let Some(exclusive_start_stream_name) = args.exclusive_start_stream_name {
        req = req.exclusive_start_stream_name(exclusive_start_stream_name);
    }
    if let Some(limit) = args.limit {
        req = req.limit(limit);
    }
    if let Some(next_token) = args.next_token {
        req = req.next_token(next_token);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
        "streamNames": resp.stream_names(),
        "hasMoreStreams": resp.has_more_streams(),
        "nextToken": resp.next_token(),
        "streamSummaries": resp.stream_summaries().iter().map(|s| serde_json::json!({
            "streamName": s.stream_name(),
            "streamArn": s.stream_arn(),
            "streamStatus": s.stream_status().as_str(),
            "streamCreationTimestamp": s.stream_creation_timestamp().map(|t| t.secs()),
        })).collect::<Vec<_>>(),
    }))
}
