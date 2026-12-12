use anyhow::{Error, Result};
use aws_sdk_dsql::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct GetCluster {
    #[arg(long)]
    pub identifier: String,
}

pub(crate) async fn get_cluster(
    client: &Client,
    args: GetCluster,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetCluster` operation to AWS SDK");
    let resp = client
        .get_cluster()
        .identifier(args.identifier)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "identifier": resp.identifier(),
        "arn": resp.arn(),
        "status": resp.status().as_str(),
        "creationTime": resp.creation_time().secs(),
        "deletionProtectionEnabled": resp.deletion_protection_enabled(),
        "encryptionDetails": resp.encryption_details().map(|v| serde_json::json!({
            "encryptionType": v.encryption_type().as_str(),
            "kmsKeyArn": v.kms_key_arn(),
            "encryptionStatus": v.encryption_status().as_str(),
        })),
        "multiRegionProperties": resp.multi_region_properties().map(|v| serde_json::json!({
            "witnessRegion": v.witness_region(),
            "clusters": v.clusters(),
        })),
    }))
}
