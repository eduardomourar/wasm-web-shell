use anyhow::{Error, Result};
use aws_sdk_route53::Client;
use clap::Args;

/// Arguments for `route53 get-hosted-zone`.
#[derive(Debug, Clone, Args)]
pub struct GetHostedZone {
    /// The ID of the hosted zone that you want to get information about.
    #[arg(long)]
    pub id: String,
}

/// Execute `route53 get-hosted-zone`.
pub(crate) async fn get_hosted_zone(
    client: &Client,
    args: GetHostedZone,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetHostedZone` operation to AWS SDK");
    let mut req = client.get_hosted_zone();
    req = req.id(&args.id);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "hostedZone": format!("{:#?}", resp.hosted_zone()),
    "delegationSet": format!("{:#?}", resp.delegation_set()),
    "vpcs": resp.vpcs().iter().map(|v| serde_json::json!({
    "vpcId": v.vpc_id(),
    "vpcRegion": v.vpc_region().map(|e| e.as_str()),
    })).collect::<Vec<_>>(),
    }))
}
