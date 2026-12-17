use anyhow::{Error, Result};
use aws_sdk_ecr::Client;
use clap::Args;

/// Arguments for `ecr describe-images`.
#[derive(Debug, Clone, Args)]
pub struct DescribeImages {
    /// The repository that contains the images to describe.
    #[arg(long)]
    pub repository_name: String,
    /// The AWS account ID associated with the registry that contains the repository.
    #[arg(long)]
    pub registry_id: Option<String>,
    /// The maximum number of repository results returned in paginated output.
    #[arg(long)]
    pub max_results: Option<i32>,
    /// The token returned from a previous paginated request.
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `ecr describe-images`.
pub(crate) async fn describe_images(
    client: &Client,
    args: DescribeImages,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeImages` operation to AWS SDK");
    let mut req = client
        .describe_images()
        .repository_name(args.repository_name);
    if let Some(ref val) = args.registry_id {
        req = req.registry_id(val);
    }
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
        "imageDetails": resp.image_details().iter().map(|d| serde_json::json!({
            "registryId": d.registry_id(),
            "repositoryName": d.repository_name(),
            "imageDigest": d.image_digest(),
            "imageTags": d.image_tags(),
            "imageSizeInBytes": d.image_size_in_bytes(),
            "imagePushedAt": d.image_pushed_at().map(|v| v.secs()),
            "imageScanStatus": d.image_scan_status().map(|v| serde_json::json!({
                "status": v.status().map(|s| s.as_str()),
                "description": v.description(),
            })),
            "lastRecordedPullTime": d.last_recorded_pull_time().map(|v| v.secs()),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
