use anyhow::{Error, Result};
use aws_sdk_opensearch::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct DescribeDomain {
    #[arg(long)]
    pub domain_name: String,
}

pub(crate) async fn describe_domain(
    client: &Client,
    args: DescribeDomain,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeDomain` operation to AWS SDK");
    let resp = client
        .describe_domain()
        .domain_name(args.domain_name)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    let status = resp.domain_status();
    Ok(serde_json::json!({
        "domainStatus": status.map(|v| serde_json::json!({
            "domainId": v.domain_id(),
            "domainName": v.domain_name(),
            "arn": v.arn(),
            "created": v.created(),
            "deleted": v.deleted(),
            "endpoint": v.endpoint(),
            "engineVersion": v.engine_version(),
            "processing": v.processing(),
            "upgradeProcessing": v.upgrade_processing(),
        })),
    }))
}
