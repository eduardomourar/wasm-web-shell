use anyhow::{Error, Result};
use aws_sdk_kms::Client;
use clap::Args;

/// Arguments for `kms describe-key`.
#[derive(Debug, Clone, Args)]
pub struct DescribeKey {
    /// Describes the specified KMS key.
    #[arg(long)]
    pub key_id: String,
    /// A list of grant tokens.
    #[arg(long)]
    pub grant_tokens: Option<Vec<String>>,
}

/// Execute `kms describe-key`.
pub(crate) async fn describe_key(
    client: &Client,
    args: DescribeKey,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeKey` operation to AWS SDK");
    let mut req = client.describe_key();
    req = req.key_id(&args.key_id);
    if let Some(val) = args.grant_tokens {
        req = req.set_grant_tokens(Some(val));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "keyMetadata": format!("{:#?}", resp.key_metadata()),
    }))
}
