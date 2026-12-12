use anyhow::{Error, Result};
use aws_sdk_rds::Client;
use clap::Args;

/// Arguments for `rds describe-db-clusters`.
#[derive(Debug, Clone, Args)]
pub struct DescribeDbClusters {
    /// The user-supplied DB cluster identifier or the Amazon Resource Name (ARN) of ...
    #[arg(long)]
    pub db_cluster_identifier: Option<String>,
    /// Specifies whether the output includes information about clusters shared from ...
    #[arg(long)]
    pub include_shared: Option<bool>,
    /// An optional pagination token provided by a previous <code>DescribeDBClusters<...
    #[arg(long)]
    pub marker: Option<String>,
    /// The maximum number of records to include in the response. If more records exi...
    #[arg(long)]
    pub max_records: Option<i32>,
}

/// Execute `rds describe-db-clusters`.
pub(crate) async fn describe_db_clusters(
    client: &Client,
    args: DescribeDbClusters,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeDbClusters` operation to AWS SDK");
    let mut req = client.describe_db_clusters();
    if let Some(ref val) = args.db_cluster_identifier {
        req = req.db_cluster_identifier(val);
    }
    if let Some(val) = args.include_shared {
        req = req.include_shared(val);
    }
    if let Some(ref val) = args.marker {
        req = req.marker(val);
    }
    if let Some(val) = args.max_records {
        req = req.max_records(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "dbClusters": resp.db_clusters().iter().map(|v| serde_json::json!({
    "activityStreamKinesisStreamName": v.activity_stream_kinesis_stream_name(),
    "activityStreamKmsKeyId": v.activity_stream_kms_key_id(),
    "activityStreamMode": v.activity_stream_mode().map(|e| e.as_str()),
    "activityStreamStatus": v.activity_stream_status().map(|e| e.as_str()),
    "allocatedStorage": v.allocated_storage(),
    "associatedRoles": v.associated_roles().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "autoMinorVersionUpgrade": v.auto_minor_version_upgrade(),
    "automaticRestartTime": v.automatic_restart_time().map(|t| t.to_string()),
    "availabilityZones": v.availability_zones().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "awsBackupRecoveryPointArn": v.aws_backup_recovery_point_arn(),
    "backtrackConsumedChangeRecords": v.backtrack_consumed_change_records(),
    "backtrackWindow": v.backtrack_window(),
    "backupRetentionPeriod": v.backup_retention_period(),
    "capacity": v.capacity(),
    "characterSetName": v.character_set_name(),
    "cloneGroupId": v.clone_group_id(),
    "clusterCreateTime": v.cluster_create_time().map(|t| t.to_string()),
    "clusterScalabilityType": v.cluster_scalability_type().map(|e| e.as_str()),
    "copyTagsToSnapshot": v.copy_tags_to_snapshot(),
    "crossAccountClone": v.cross_account_clone(),
    "customEndpoints": v.custom_endpoints().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "dbClusterArn": v.db_cluster_arn(),
    "dbClusterIdentifier": v.db_cluster_identifier(),
    "dbClusterInstanceClass": v.db_cluster_instance_class(),
    "dbClusterMembers": v.db_cluster_members().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "dbClusterOptionGroupMemberships": v.db_cluster_option_group_memberships().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "dbClusterParameterGroup": v.db_cluster_parameter_group(),
    "dbSubnetGroup": v.db_subnet_group(),
    "dbSystemId": v.db_system_id(),
    "databaseInsightsMode": v.database_insights_mode().map(|e| e.as_str()),
    "databaseName": v.database_name(),
    "dbClusterResourceId": v.db_cluster_resource_id(),
    "deletionProtection": v.deletion_protection(),
    "domainMemberships": v.domain_memberships().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    "marker": resp.marker(),
    }))
}
