use anyhow::{Error, Result};
use aws_sdk_sns::Client;
use clap::Args;

/// Arguments for `sns get-topic-attributes`.
#[derive(Debug, Clone, Args)]
pub struct GetTopicAttributes {
    /// The ARN of the topic whose properties you want to get.
    #[arg(long)]
    pub topic_arn: String,
}

/// Execute `sns get-topic-attributes`.
pub(crate) async fn get_topic_attributes(
    client: &Client,
    args: GetTopicAttributes,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetTopicAttributes` operation to AWS SDK");
    let mut req = client.get_topic_attributes();
    req = req.topic_arn(&args.topic_arn);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "attributes": format!("{:#?}", resp.attributes()),
    }))
}
