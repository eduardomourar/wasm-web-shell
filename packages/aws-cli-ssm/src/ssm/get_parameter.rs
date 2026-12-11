use anyhow::{Error, Result};
use aws_sdk_ssm::Client;
use clap::Args;

/// Arguments for `ssm get-parameter`.
#[derive(Debug, Clone, Args)]
pub struct GetParameter {
    /// The name or Amazon Resource Name (ARN) of the parameter that you want to quer...
    #[arg(long)]
    pub name: String,
    /// Return decrypted values for secure string parameters. This flag is ignored for
    #[arg(long)]
    pub with_decryption: Option<bool>,
}

/// Execute `ssm get-parameter`.
pub(crate) async fn get_parameter(
    client: &Client,
    args: GetParameter,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetParameter` operation to AWS SDK");
    let mut req = client.get_parameter();
    req = req.name(&args.name);
    if let Some(val) = args.with_decryption {
        req = req.with_decryption(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "parameter": format!("{:#?}", resp.parameter()),
    }))
}
