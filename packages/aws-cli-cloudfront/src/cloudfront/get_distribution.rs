use anyhow::{Error, Result};
use aws_sdk_cloudfront::Client;
use clap::Args;

/// Arguments for `cloudfront get-distribution`.
#[derive(Debug, Clone, Args)]
pub struct GetDistribution {
    /// The distribution's ID.
    #[arg(long)]
    pub id: String,
}

/// Execute `cloudfront get-distribution`.
pub(crate) async fn get_distribution(
    client: &Client,
    args: GetDistribution,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetDistribution` operation to AWS SDK");
    let resp = client.get_distribution().id(args.id).send().await?;
    Ok(serde_json::json!({
        "distribution": resp.distribution().map(|d| serde_json::json!({
            "id": d.id(),
            "arn": d.arn(),
            "status": d.status(),
            "lastModifiedTime": d.last_modified_time().secs(),
            "inProgressInvalidationBatches": d.in_progress_invalidation_batches(),
            "domainName": d.domain_name(),
            "distributionConfig": d.distribution_config().map(|c| serde_json::json!({
                "callerReference": c.caller_reference(),
                "comment": c.comment(),
                "enabled": c.enabled(),
                "priceClass": c.price_class().map(|p| p.as_str()),
                "webAclId": c.web_acl_id(),
            })),
        })),
    }))
}
