use anyhow::{Error, Result};
use aws_sdk_glacier::Client;
use clap::Args;

/// Arguments for `glacier describe-vault`.
#[derive(Debug, Clone, Args)]
pub struct DescribeVault {
    /// The <code>AccountId</code> value is the AWS account ID of the account that ow...
    #[arg(long)]
    pub account_id: String,
    /// The name of the vault.
    #[arg(long)]
    pub vault_name: String,
}

/// Execute `glacier describe-vault`.
pub(crate) async fn describe_vault(
    client: &Client,
    args: DescribeVault,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeVault` operation to AWS SDK");
    let mut req = client.describe_vault();
    req = req.account_id(&args.account_id);
    req = req.vault_name(&args.vault_name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "creationDate": resp.creation_date(),
    "lastInventoryDate": resp.last_inventory_date(),
    "numberOfArchives": resp.number_of_archives(),
    "sizeInBytes": resp.size_in_bytes(),
    "vaultArn": resp.vault_arn(),
    "vaultName": resp.vault_name(),
    }))
}
