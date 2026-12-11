use anyhow::{Error, Result};
use aws_sdk_opensearch::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListDomainNames {
    #[arg(long)]
    pub engine_type: Option<String>,
}

pub(crate) async fn list_domain_names(
    client: &Client,
    args: ListDomainNames,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListDomainNames` operation to AWS SDK");
    let mut req = client.list_domain_names();
    if let Some(ref val) = args.engine_type {
        req = req.engine_type(val.as_str().into());
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "domainNames": resp.domain_names().iter().map(|v| serde_json::json!({
            "domainName": v.domain_name(),
            "engineType": v.engine_type().map(|v| v.as_str()),
        })).collect::<Vec<_>>(),
    }))
}
