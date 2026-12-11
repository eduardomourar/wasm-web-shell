use anyhow::{Error, Result};
use aws_sdk_iam::Client;
use clap::Args;

/// Arguments for `iam get-user`.
#[derive(Debug, Clone, Args)]
pub struct GetUser {
    /// The name of the user to get information about.
    #[arg(long)]
    pub user_name: Option<String>,
}

/// Execute `iam get-user`.
pub(crate) async fn get_user(client: &Client, args: GetUser) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetUser` operation to AWS SDK");
    let mut req = client.get_user();
    if let Some(ref val) = args.user_name {
        req = req.user_name(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "user": format!("{:#?}", resp.user()),
    }))
}
