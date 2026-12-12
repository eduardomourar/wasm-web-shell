use anyhow::{Error, Result};
use aws_sdk_kinesis::Client;
use clap::Args;

/// Arguments for `kinesis describe-stream-summary`.
#[derive(Debug, Clone, Args)]
pub struct DescribeStreamSummary {
    /// The name of the stream to describe.
    #[arg(long)]
    pub stream_name: Option<String>,
    /// The ARN of the stream to describe.
    #[arg(long)]
    pub stream_arn: Option<String>,
}

/// Execute `kinesis describe-stream-summary`.
pub(crate) async fn describe_stream_summary(
    client: &Client,
    args: DescribeStreamSummary,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeStreamSummary` operation to AWS SDK");
    let mut req = client.describe_stream_summary();
    if let Some(stream_name) = args.stream_name {
        req = req.stream_name(stream_name);
    }
    if let Some(stream_arn) = args.stream_arn {
        req = req.stream_arn(stream_arn);
    }
    let resp = req.send().await?;
    let summary = resp.stream_description_summary();
    Ok(serde_json::json!({
        "streamDescriptionSummary": summary.map(|summary| serde_json::json!({
            "streamName": summary.stream_name(),
            "streamArn": summary.stream_arn(),
            "streamStatus": summary.stream_status().as_str(),
            "retentionPeriodHours": summary.retention_period_hours(),
            "streamCreationTimestamp": summary.stream_creation_timestamp().secs(),
            "openShardCount": summary.open_shard_count(),
            "consumerCount": summary.consumer_count(),
            "encryptionType": summary.encryption_type().map(|e| e.as_str()),
        })),
    }))
}
