use anyhow::{Error, Result};
use aws_sdk_iam::Client;
use clap::Args;

/// Arguments for `iam get-role`.
#[derive(Debug, Clone, Args)]
pub struct GetRole {
    /// The name of the IAM role to get information about.
    #[arg(long)]
    pub role_name: String,
}

/// Execute `iam get-role`.
pub(crate) async fn get_role(client: &Client, args: GetRole) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetRole` operation to AWS SDK");
    let mut req = client.get_role();
    req = req.role_name(&args.role_name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "role": format!("{:#?}", resp.role()),
    }))
}
