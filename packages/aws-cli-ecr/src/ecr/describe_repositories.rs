use anyhow::{Error, Result};
use aws_sdk_ecr::Client;
use clap::Args;

/// Arguments for `ecr describe-repositories`.
#[derive(Debug, Clone, Args)]
pub struct DescribeRepositories {
    /// A list of repositories to describe. If omitted, all repositories are described.
    #[arg(long)]
    pub repository_names: Option<Vec<String>>,
    /// The AWS account ID associated with the registry that contains the repositories.
    #[arg(long)]
    pub registry_id: Option<String>,
    /// The maximum number of repository results returned in paginated output.
    #[arg(long)]
    pub max_results: Option<i32>,
    /// The token returned from a previous paginated request.
    #[arg(long)]
    pub next_token: Option<String>,
}

/// Execute `ecr describe-repositories`.
pub(crate) async fn describe_repositories(
    client: &Client,
    args: DescribeRepositories,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeRepositories` operation to AWS SDK");
    let mut req = client.describe_repositories();
    if let Some(val) = args.repository_names {
        req = req.set_repository_names(Some(val));
    }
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
        "repositories": resp.repositories().iter().map(|r| serde_json::json!({
            "repositoryArn": r.repository_arn(),
            "registryId": r.registry_id(),
            "repositoryName": r.repository_name(),
            "repositoryUri": r.repository_uri(),
            "createdAt": r.created_at().map(|v| v.secs()),
            "imageTagMutability": r.image_tag_mutability().map(|v| v.as_str()),
            "imageScanningConfiguration": r.image_scanning_configuration().map(|v| serde_json::json!({
                "scanOnPush": v.scan_on_push(),
            })),
            "encryptionConfiguration": r.encryption_configuration().map(|v| serde_json::json!({
                "encryptionType": v.encryption_type().as_str(),
                "kmsKey": v.kms_key(),
            })),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
