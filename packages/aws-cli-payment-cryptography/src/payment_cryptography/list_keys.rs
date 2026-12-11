use anyhow::{Error, Result};
use aws_sdk_paymentcryptography::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListKeysArgs {
    #[arg(long)]
    pub key_state: Option<String>,
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_keys(
    client: &Client,
    args: ListKeysArgs,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListKeys` operation to AWS SDK");
    let mut req = client.list_keys();
    if let Some(ref val) = args.key_state {
        req = req.key_state(val.as_str().into());
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "keys": resp.keys().iter().map(|v| serde_json::json!({
            "keyArn": v.key_arn(),
            "keyState": v.key_state().as_str(),
            "keyCheckValue": v.key_check_value(),
            "exportable": v.exportable(),
            "enabled": v.enabled(),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
