use anyhow::{Error, Result};
use aws_sdk_redshift::Client;
use clap::Args;

/// Arguments for `redshift describe-cluster-snapshots`.
#[derive(Debug, Clone, Args)]
pub struct DescribeClusterSnapshots {
    /// A value that indicates whether to return snapshots only for an existing cluster.
    #[arg(long)]
    pub cluster_exists: Option<bool>,
    /// The identifier of the cluster which generated the requested snapshots.
    #[arg(long)]
    pub cluster_identifier: Option<String>,
    /// An optional parameter that specifies the starting point to return a set of re...
    #[arg(long)]
    pub marker: Option<String>,
    /// The maximum number of response records to return in each call. If the number of
    #[arg(long)]
    pub max_records: Option<i32>,
    /// The Amazon Web Services account used to create or copy the snapshot. Use this...
    #[arg(long)]
    pub owner_account: Option<String>,
    /// The Amazon Resource Name (ARN) of the snapshot associated with the message to...
    #[arg(long)]
    pub snapshot_arn: Option<String>,
    /// The snapshot identifier of the snapshot about which to return
    #[arg(long)]
    pub snapshot_identifier: Option<String>,
    /// The type of snapshots for which you are requesting information. By default,
    #[arg(long)]
    pub snapshot_type: Option<String>,
}

/// Execute `redshift describe-cluster-snapshots`.
pub(crate) async fn describe_cluster_snapshots(
    client: &Client,
    args: DescribeClusterSnapshots,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeClusterSnapshots` operation to AWS SDK");
    let mut req = client.describe_cluster_snapshots();
    if let Some(val) = args.cluster_exists {
        req = req.cluster_exists(val);
    }
    if let Some(ref val) = args.cluster_identifier {
        req = req.cluster_identifier(val);
    }
    if let Some(ref val) = args.marker {
        req = req.marker(val);
    }
    if let Some(val) = args.max_records {
        req = req.max_records(val);
    }
    if let Some(ref val) = args.owner_account {
        req = req.owner_account(val);
    }
    if let Some(ref val) = args.snapshot_arn {
        req = req.snapshot_arn(val);
    }
    if let Some(ref val) = args.snapshot_identifier {
        req = req.snapshot_identifier(val);
    }
    if let Some(ref val) = args.snapshot_type {
        req = req.snapshot_type(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "marker": resp.marker(),
    "snapshots": resp.snapshots().iter().map(|v| serde_json::json!({
    "accountsWithRestoreAccess": v.accounts_with_restore_access().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "availabilityZone": v.availability_zone(),
    "clusterCreateTime": v.cluster_create_time().map(|t| t.to_string()),
    "clusterIdentifier": v.cluster_identifier(),
    "clusterVersion": v.cluster_version(),
    "dbName": v.db_name(),
    "elapsedTimeInSeconds": v.elapsed_time_in_seconds(),
    "encrypted": v.encrypted(),
    "encryptedWithHsm": v.encrypted_with_hsm(),
    "engineFullVersion": v.engine_full_version(),
    "enhancedVpcRouting": v.enhanced_vpc_routing(),
    "estimatedSecondsToCompletion": v.estimated_seconds_to_completion(),
    "kmsKeyId": v.kms_key_id(),
    "maintenanceTrackName": v.maintenance_track_name(),
    "manualSnapshotRemainingDays": v.manual_snapshot_remaining_days(),
    "manualSnapshotRetentionPeriod": v.manual_snapshot_retention_period(),
    "masterPasswordSecretArn": v.master_password_secret_arn(),
    "masterPasswordSecretKmsKeyId": v.master_password_secret_kms_key_id(),
    "masterUsername": v.master_username(),
    "nodeType": v.node_type(),
    "numberOfNodes": v.number_of_nodes(),
    "ownerAccount": v.owner_account(),
    "port": v.port(),
    "restorableNodeTypes": v.restorable_node_types().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "snapshotArn": v.snapshot_arn(),
    "snapshotCreateTime": v.snapshot_create_time().map(|t| t.to_string()),
    "snapshotIdentifier": v.snapshot_identifier(),
    "snapshotRetentionStartTime": v.snapshot_retention_start_time().map(|t| t.to_string()),
    "snapshotType": v.snapshot_type(),
    "sourceRegion": v.source_region(),
    "status": v.status(),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "vpcId": v.vpc_id(),
    })).collect::<Vec<_>>(),
    }))
}
