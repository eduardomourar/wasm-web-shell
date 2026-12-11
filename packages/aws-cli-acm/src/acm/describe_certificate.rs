use anyhow::{Error, Result};
use aws_sdk_acm::Client;
use clap::Args;

/// Arguments for `acm describe-certificate`.
#[derive(Debug, Clone, Args)]
pub struct DescribeCertificate {
    /// The Amazon Resource Name (ARN) of the ACM certificate.
    #[arg(long)]
    pub certificate_arn: String,
}

/// Execute `acm describe-certificate`.
pub(crate) async fn describe_certificate(
    client: &Client,
    args: DescribeCertificate,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeCertificate` operation to AWS SDK");
    let mut req = client.describe_certificate();
    req = req.certificate_arn(&args.certificate_arn);
    let resp = req.send().await?;
    let certificate = resp.certificate().map(|c| {
        serde_json::json!({
        "certificateArn": c.certificate_arn(),
        "domainName": c.domain_name(),
        "subjectAlternativeNames": c.subject_alternative_names(),
        "subject": c.subject(),
        "issuer": c.issuer(),
        "serial": c.serial(),
        "status": c.status().map(|s| s.as_str()),
        "type": c.r#type().map(|t| t.as_str()),
        "keyAlgorithm": c.key_algorithm().map(|k| k.as_str()),
        "signatureAlgorithm": c.signature_algorithm(),
        "inUseBy": c.in_use_by(),
        "notBefore": c.not_before().map(|d| d.secs()),
        "notAfter": c.not_after().map(|d| d.secs()),
        "createdAt": c.created_at().map(|d| d.secs()),
        "issuedAt": c.issued_at().map(|d| d.secs()),
        })
    });
    Ok(serde_json::json!({
        "certificate": certificate,
    }))
}
