use anyhow::{Error, Result};
use aws_sdk_secretsmanager::Client;
use clap::Args;

/// Arguments for `secretsmanager describe-secret`.
#[derive(Debug, Clone, Args)]
pub struct DescribeSecret {
    /// The ARN or name of the secret.
    #[arg(long)]
    pub secret_id: String,
}

/// Execute `secretsmanager describe-secret`.
pub(crate) async fn describe_secret(
    client: &Client,
    args: DescribeSecret,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeSecret` operation to AWS SDK");
    let mut req = client.describe_secret();
    req = req.secret_id(&args.secret_id);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "arn": resp.arn(),
    "createdDate": resp.created_date().map(|v| v.to_string()),
    "deletedDate": resp.deleted_date().map(|v| v.to_string()),
    "description": resp.description(),
    "externalSecretRotationMetadata": resp.external_secret_rotation_metadata().iter().map(|v| serde_json::json!({
    "key": v.key(),
    "value": v.value(),
    })).collect::<Vec<_>>(),
    "externalSecretRotationRoleArn": resp.external_secret_rotation_role_arn(),
    "kmsKeyId": resp.kms_key_id(),
    "lastAccessedDate": resp.last_accessed_date().map(|v| v.to_string()),
    "lastChangedDate": resp.last_changed_date().map(|v| v.to_string()),
    "lastRotatedDate": resp.last_rotated_date().map(|v| v.to_string()),
    "name": resp.name(),
    "nextRotationDate": resp.next_rotation_date().map(|v| v.to_string()),
    "owningService": resp.owning_service(),
    "primaryRegion": resp.primary_region(),
    "replicationStatus": resp.replication_status().iter().map(|v| serde_json::json!({
    "kmsKeyId": v.kms_key_id(),
    "lastAccessedDate": v.last_accessed_date().map(|t| t.to_string()),
    "region": v.region(),
    "status": v.status().map(|e| e.as_str()),
    "statusMessage": v.status_message(),
    })).collect::<Vec<_>>(),
    }))
}
