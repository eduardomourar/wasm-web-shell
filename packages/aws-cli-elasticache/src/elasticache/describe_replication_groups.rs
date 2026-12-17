use anyhow::{Error, Result};
use aws_sdk_elasticache::Client;
use clap::Args;

/// Arguments for `elasticache describe-replication-groups`.
#[derive(Debug, Clone, Args)]
pub struct DescribeReplicationGroups {
    /// An optional marker returned from a prior request. Use this marker for paginat...
    #[arg(long)]
    pub marker: Option<String>,
    /// The maximum number of records to include in the response. If more records exi...
    #[arg(long)]
    pub max_records: Option<i32>,
    /// The identifier for the replication group to be described. This parameter is n...
    #[arg(long)]
    pub replication_group_id: Option<String>,
}

/// Execute `elasticache describe-replication-groups`.
pub(crate) async fn describe_replication_groups(
    client: &Client,
    args: DescribeReplicationGroups,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeReplicationGroups` operation to AWS SDK");
    let mut req = client.describe_replication_groups();
    if let Some(ref val) = args.marker {
        req = req.marker(val);
    }
    if let Some(val) = args.max_records {
        req = req.max_records(val);
    }
    if let Some(ref val) = args.replication_group_id {
        req = req.replication_group_id(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "marker": resp.marker(),
    "replicationGroups": resp.replication_groups().iter().map(|v| serde_json::json!({
    "arn": v.arn(),
    "atRestEncryptionEnabled": v.at_rest_encryption_enabled(),
    "authTokenEnabled": v.auth_token_enabled(),
    "authTokenLastModifiedDate": v.auth_token_last_modified_date().map(|t| t.to_string()),
    "autoMinorVersionUpgrade": v.auto_minor_version_upgrade(),
    "automaticFailover": v.automatic_failover().map(|e| e.as_str()),
    "cacheNodeType": v.cache_node_type(),
    "clusterEnabled": v.cluster_enabled(),
    "clusterMode": v.cluster_mode().map(|e| e.as_str()),
    "dataTiering": v.data_tiering().map(|e| e.as_str()),
    "description": v.description(),
    "durability": v.durability().map(|e| e.as_str()),
    "effectiveDurability": v.effective_durability().map(|e| e.as_str()),
    "engine": v.engine(),
    "ipDiscovery": v.ip_discovery().map(|e| e.as_str()),
    "kmsKeyId": v.kms_key_id(),
    "logDeliveryConfigurations": v.log_delivery_configurations().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "memberClusters": v.member_clusters().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "memberClustersOutpostArns": v.member_clusters_outpost_arns().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "multiAz": v.multi_az().map(|e| e.as_str()),
    "networkType": v.network_type().map(|e| e.as_str()),
    "nodeGroups": v.node_groups().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "replicationGroupCreateTime": v.replication_group_create_time().map(|t| t.to_string()),
    "replicationGroupId": v.replication_group_id(),
    "snapshotRetentionLimit": v.snapshot_retention_limit(),
    "snapshotWindow": v.snapshot_window(),
    "snapshottingClusterId": v.snapshotting_cluster_id(),
    "status": v.status(),
    "storageEncryptionType": v.storage_encryption_type().map(|e| e.as_str()),
    "transitEncryptionEnabled": v.transit_encryption_enabled(),
    "transitEncryptionMode": v.transit_encryption_mode().map(|e| e.as_str()),
    "userGroupIds": v.user_group_ids().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    }))
}
