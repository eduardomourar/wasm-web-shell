use anyhow::{Error, Result};
use aws_sdk_codebuild::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListProjects {
    #[arg(long)]
    pub sort_by: Option<String>,
    #[arg(long)]
    pub sort_order: Option<String>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_projects(
    client: &Client,
    args: ListProjects,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListProjects` operation to AWS SDK");
    let mut req = client.list_projects();
    if let Some(ref val) = args.sort_by {
        req = req.sort_by(val.as_str().into());
    }
    if let Some(ref val) = args.sort_order {
        req = req.sort_order(val.as_str().into());
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "projects": resp.projects(),
        "nextToken": resp.next_token(),
    }))
}
