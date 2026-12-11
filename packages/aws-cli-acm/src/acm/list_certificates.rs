use anyhow::{Error, Result};
use aws_sdk_acm::Client;
use aws_sdk_acm::types::CertificateStatus;
use clap::Args;

/// Arguments for `acm list-certificates`.
#[derive(Debug, Clone, Args)]
pub struct ListCertificates {
    /// Filter the certificate list by status value.
    #[arg(long)]
    pub certificate_statuses: Option<Vec<String>>,
    /// The maximum number of items to return in the response.
    #[arg(long)]
    pub max_items: Option<i32>,
    /// The token for the next page of results, from a previous response.
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `acm list-certificates`.
pub(crate) async fn list_certificates(
    client: &Client,
    args: ListCertificates,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListCertificates` operation to AWS SDK");
    let mut req = client.list_certificates();
    if let Some(statuses) = args.certificate_statuses {
        let statuses = statuses
            .into_iter()
            .map(|s| CertificateStatus::from(s.as_str()))
            .collect::<Vec<_>>();
        req = req.set_certificate_statuses(Some(statuses));
    }
    if let Some(val) = args.max_items {
        req = req.max_items(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "certificateSummaryList": resp.certificate_summary_list().iter().map(|v| serde_json::json!({
    "certificateArn": v.certificate_arn(),
    "domainName": v.domain_name(),
    "status": v.status().map(|s| s.as_str()),
    "type": v.r#type().map(|t| t.as_str()),
    "inUse": v.in_use(),
    "notBefore": v.not_before().map(|d| d.secs()),
    "notAfter": v.not_after().map(|d| d.secs()),
    "createdAt": v.created_at().map(|d| d.secs()),
    })).collect::<Vec<_>>(),
    "nextToken": resp.next_token(),
    }))
}
