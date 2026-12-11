use anyhow::{Error, Result};
use aws_sdk_appconfig::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListApplications {}

pub(crate) async fn list_applications(
    client: &Client,
    ListApplications {}: ListApplications,
) -> Result<serde_json::Value, Error> {
    tracing::trace!("Preparing ListApplications operation to AWS SDK");
    let operation = client.list_applications();

    let resp = operation.send().await.map_err(anyhow::Error::from)?;
    let items: Vec<serde_json::Value> = resp
        .items()
        .iter()
        .map(|app| {
            serde_json::json!({
                "id": app.id(),
                "name": app.name(),
                "description": app.description(),
            })
        })
        .collect();
    Ok(serde_json::json!({ "items": items }))
}
