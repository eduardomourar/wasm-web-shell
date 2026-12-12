use anyhow::{Error, Result};
use aws_sdk_ec2::Client;
use clap::Args;

/// Arguments for `ec2 describe-images`.
#[derive(Debug, Clone, Args)]
pub struct DescribeImages {
    /// Checks whether you have the required permissions for the action, without actu...
    #[arg(long)]
    pub dry_run: Option<bool>,
    /// Scopes the images by users with explicit launch permissions. Specify an Amazo...
    #[arg(long)]
    pub executable_users: Option<Vec<String>>,
    /// The image IDs.
    #[arg(long)]
    pub image_ids: Option<Vec<String>>,
    /// Specifies whether to include deprecated AMIs.
    #[arg(long)]
    pub include_deprecated: Option<bool>,
    /// Specifies whether to include disabled AMIs.
    #[arg(long)]
    pub include_disabled: Option<bool>,
    /// The maximum number of items to return for this request.
    #[arg(long)]
    pub max_results: Option<i32>,
    /// The token returned from a previous paginated request. Pagination continues fr...
    #[arg(long)]
    pub next_token: Option<String>,
    /// Scopes the results to images with the specified owners. You can specify a com...
    #[arg(long)]
    pub owners: Option<Vec<String>>,
}

/// Execute `ec2 describe-images`.
pub(crate) async fn describe_images(
    client: &Client,
    args: DescribeImages,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeImages` operation to AWS SDK");
    let mut req = client.describe_images();
    if let Some(val) = args.dry_run {
        req = req.dry_run(val);
    }
    if let Some(val) = args.executable_users {
        req = req.set_executable_users(Some(val));
    }
    if let Some(val) = args.image_ids {
        req = req.set_image_ids(Some(val));
    }
    if let Some(val) = args.include_deprecated {
        req = req.include_deprecated(val);
    }
    if let Some(val) = args.include_disabled {
        req = req.include_disabled(val);
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    if let Some(val) = args.owners {
        req = req.set_owners(Some(val));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "images": resp.images().iter().map(|v| serde_json::json!({
    "architecture": v.architecture().map(|e| e.as_str()),
    "blockDeviceMappings": v.block_device_mappings().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "bootMode": v.boot_mode().map(|e| e.as_str()),
    "creationDate": v.creation_date(),
    "deprecationTime": v.deprecation_time(),
    "deregistrationProtection": v.deregistration_protection(),
    "description": v.description(),
    "enaSupport": v.ena_support(),
    "freeTierEligible": v.free_tier_eligible(),
    "hypervisor": v.hypervisor().map(|e| e.as_str()),
    "imageAllowed": v.image_allowed(),
    "imageId": v.image_id(),
    "imageLocation": v.image_location(),
    "imageOwnerAlias": v.image_owner_alias(),
    "imageType": v.image_type().map(|e| e.as_str()),
    "imageWatermarks": v.image_watermarks().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "imdsSupport": v.imds_support().map(|e| e.as_str()),
    "kernelId": v.kernel_id(),
    "lastLaunchedTime": v.last_launched_time(),
    "name": v.name(),
    "ownerId": v.owner_id(),
    "platform": v.platform().map(|e| e.as_str()),
    "platformDetails": v.platform_details(),
    "productCodes": v.product_codes().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "public": v.public(),
    "ramdiskId": v.ramdisk_id(),
    "rootDeviceName": v.root_device_name(),
    "rootDeviceType": v.root_device_type().map(|e| e.as_str()),
    "sourceImageId": v.source_image_id(),
    "sourceImageRegion": v.source_image_region(),
    "sourceInstanceId": v.source_instance_id(),
    "sriovNetSupport": v.sriov_net_support(),
    "state": v.state().map(|e| e.as_str()),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
