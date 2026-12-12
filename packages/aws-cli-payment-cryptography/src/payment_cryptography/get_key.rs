use anyhow::{Error, Result};
use aws_sdk_paymentcryptography::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct GetKeyArgs {
    #[arg(long)]
    pub key_identifier: String,
}

pub(crate) async fn get_key(client: &Client, args: GetKeyArgs) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetKey` operation to AWS SDK");
    let resp = client
        .get_key()
        .key_identifier(args.key_identifier)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "key": resp.key().map(|v| serde_json::json!({
            "keyArn": v.key_arn(),
            "keyState": v.key_state().as_str(),
            "keyCheckValue": v.key_check_value(),
            "exportable": v.exportable(),
            "enabled": v.enabled(),
            "createTimestamp": v.create_timestamp().secs(),
            "usageStartTimestamp": v.usage_start_timestamp().map(|t| t.secs()),
            "usageStopTimestamp": v.usage_stop_timestamp().map(|t| t.secs()),
        })),
    }))
}
