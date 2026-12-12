use anyhow::{Error, Result};
use aws_sdk_eks::Client;
use clap::Args;

/// Arguments for `eks describe-cluster`.
#[derive(Debug, Clone, Args)]
pub struct DescribeCluster {
    /// The name of your cluster.
    #[arg(long)]
    pub name: String,
}

/// Execute `eks describe-cluster`.
pub(crate) async fn describe_cluster(
    client: &Client,
    args: DescribeCluster,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeCluster` operation to AWS SDK");
    let mut req = client.describe_cluster();
    req = req.name(&args.name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "cluster": format!("{:#?}", resp.cluster()),
    }))
}
