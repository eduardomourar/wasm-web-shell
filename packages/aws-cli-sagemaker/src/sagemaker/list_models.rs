use anyhow::{Error, Result};
use aws_sdk_sagemaker::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListModels {
    #[arg(long)]
    pub name_contains: Option<String>,
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_models(
    client: &Client,
    args: ListModels,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListModels` operation to AWS SDK");
    let mut req = client.list_models();
    if let Some(ref val) = args.name_contains {
        req = req.name_contains(val);
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "models": resp.models().iter().map(|v| serde_json::json!({
            "modelName": v.model_name(),
            "modelArn": v.model_arn(),
            "creationTime": v.creation_time().map(|t| t.secs()),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
