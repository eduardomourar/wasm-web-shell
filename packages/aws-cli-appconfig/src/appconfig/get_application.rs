use anyhow::{Error, Result};
use aws_sdk_appconfig::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct GetApplication {
    #[arg(long)]
    pub application_id: String,
}

pub(crate) async fn get_application(
    client: &Client,
    GetApplication { application_id }: GetApplication,
) -> Result<serde_json::Value, Error> {
    tracing::trace!("Preparing GetApplication operation to AWS SDK");
    let operation = client.get_application().application_id(application_id);

    let resp = operation.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "id": resp.id(),
        "name": resp.name(),
        "description": resp.description(),
    }))
}
