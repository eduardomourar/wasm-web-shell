use anyhow::{Error, Result};
use aws_sdk_dsql::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListClusters {
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_clusters(
    client: &Client,
    args: ListClusters,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListClusters` operation to AWS SDK");
    let mut req = client.list_clusters();
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "clusters": resp.clusters().iter().map(|v| serde_json::json!({
            "identifier": v.identifier(),
            "arn": v.arn(),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
