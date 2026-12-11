use anyhow::{Error, Result};
use aws_sdk_dynamodb::Client;
use clap::Args;

/// Arguments for `dynamodb describe-table`.
#[derive(Debug, Clone, Args)]
pub struct DescribeTable {
    /// The name of the table to describe. You can also provide the Amazon Resource N...
    #[arg(long)]
    pub table_name: String,
}

/// Execute `dynamodb describe-table`.
pub(crate) async fn describe_table(
    client: &Client,
    args: DescribeTable,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeTable` operation to AWS SDK");
    let mut req = client.describe_table();
    req = req.table_name(&args.table_name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "table": format!("{:#?}", resp.table()),
    }))
}
