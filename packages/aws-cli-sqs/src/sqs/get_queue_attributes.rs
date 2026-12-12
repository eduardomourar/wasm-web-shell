use anyhow::{Error, Result};
use aws_sdk_sqs::Client;
use clap::Args;

/// Arguments for `sqs get-queue-attributes`.
#[derive(Debug, Clone, Args)]
pub struct GetQueueAttributes {
    /// The URL of the Amazon SQS queue whose attribute information is retrieved.
    #[arg(long)]
    pub queue_url: String,
    /// A list of attributes for which to retrieve information.
    #[arg(long)]
    pub attribute_names: Option<Vec<String>>,
}

/// Execute `sqs get-queue-attributes`.
pub(crate) async fn get_queue_attributes(
    client: &Client,
    args: GetQueueAttributes,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetQueueAttributes` operation to AWS SDK");
    let mut req = client.get_queue_attributes();
    req = req.queue_url(&args.queue_url);
    if let Some(val) = args.attribute_names {
        req = req.set_attribute_names(Some(val.into_iter().map(|s| s.as_str().into()).collect()));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "attributes": format!("{:#?}", resp.attributes()),
    }))
}
