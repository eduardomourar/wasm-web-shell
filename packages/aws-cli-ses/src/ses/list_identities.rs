use anyhow::{Error, Result};
use aws_sdk_ses::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListIdentities {
    #[arg(long)]
    pub identity_type: Option<String>,
    #[arg(long)]
    pub max_items: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_identities(
    client: &Client,
    args: ListIdentities,
) -> Result<serde_json::Value, Error> {
    tracing::trace!("Preparing ListIdentities operation to AWS SDK");
    let mut operation = client.list_identities();
    operation = operation.set_identity_type(args.identity_type.as_deref().map(Into::into));
    operation = operation.set_max_items(args.max_items);
    operation = operation.set_next_token(args.next_token);

    let resp = operation.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "identities": resp.identities(),
        "nextToken": resp.next_token(),
    }))
}
