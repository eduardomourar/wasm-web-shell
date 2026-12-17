use anyhow::{Error, Result};
use aws_sdk_cloudtrail::Client;
use clap::Args;

/// Arguments for `cloudtrail describe-trails`.
#[derive(Debug, Clone, Args)]
pub struct DescribeTrails {
    /// Specifies whether to include shadow trails in the response. A shadow trail is...
    #[arg(long)]
    pub include_shadow_trails: Option<bool>,
    /// Specifies a list of trail names, trail ARNs, or both, of the trails to descri...
    #[arg(long)]
    pub trail_name_list: Option<Vec<String>>,
}

/// Execute `cloudtrail describe-trails`.
pub(crate) async fn describe_trails(
    client: &Client,
    args: DescribeTrails,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeTrails` operation to AWS SDK");
    let mut req = client.describe_trails();
    if let Some(val) = args.include_shadow_trails {
        req = req.include_shadow_trails(val);
    }
    if let Some(val) = args.trail_name_list {
        req = req.set_trail_name_list(Some(val));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "trailList": resp.trail_list().iter().map(|v| serde_json::json!({
    "cloudWatchLogsLogGroupArn": v.cloud_watch_logs_log_group_arn(),
    "cloudWatchLogsRoleArn": v.cloud_watch_logs_role_arn(),
    "hasCustomEventSelectors": v.has_custom_event_selectors(),
    "hasInsightSelectors": v.has_insight_selectors(),
    "homeRegion": v.home_region(),
    "includeGlobalServiceEvents": v.include_global_service_events(),
    "isMultiRegionTrail": v.is_multi_region_trail(),
    "isOrganizationTrail": v.is_organization_trail(),
    "kmsKeyId": v.kms_key_id(),
    "logFileValidationEnabled": v.log_file_validation_enabled(),
    "name": v.name(),
    "s3BucketName": v.s3_bucket_name(),
    "s3KeyPrefix": v.s3_key_prefix(),
    "snsTopicArn": v.sns_topic_arn(),
    "trailArn": v.trail_arn(),
    })).collect::<Vec<_>>(),
    }))
}
