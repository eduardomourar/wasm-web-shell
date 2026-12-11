use anyhow::{Error, Result};
use aws_sdk_ec2::Client;
use clap::Args;

/// Arguments for `ec2 describe-key-pairs`.
#[derive(Debug, Clone, Args)]
pub struct DescribeKeyPairs {
    /// Checks whether you have the required permissions for the action, without actu...
    #[arg(long)]
    pub dry_run: Option<bool>,
    /// If <code>true</code>, the public key material is included in the response.
    #[arg(long)]
    pub include_public_key: Option<bool>,
    /// The key pair names.
    #[arg(long)]
    pub key_names: Option<Vec<String>>,
    /// The IDs of the key pairs.
    #[arg(long)]
    pub key_pair_ids: Option<Vec<String>>,
}

/// Execute `ec2 describe-key-pairs`.
pub(crate) async fn describe_key_pairs(
    client: &Client,
    args: DescribeKeyPairs,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeKeyPairs` operation to AWS SDK");
    let mut req = client.describe_key_pairs();
    if let Some(val) = args.dry_run {
        req = req.dry_run(val);
    }
    if let Some(val) = args.include_public_key {
        req = req.include_public_key(val);
    }
    if let Some(val) = args.key_names {
        req = req.set_key_names(Some(val));
    }
    if let Some(val) = args.key_pair_ids {
        req = req.set_key_pair_ids(Some(val));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "keyPairs": resp.key_pairs().iter().map(|v| serde_json::json!({
    "createTime": v.create_time().map(|t| t.to_string()),
    "keyFingerprint": v.key_fingerprint(),
    "keyName": v.key_name(),
    "keyPairId": v.key_pair_id(),
    "keyType": v.key_type().map(|e| e.as_str()),
    "publicKey": v.public_key(),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    }))
}
