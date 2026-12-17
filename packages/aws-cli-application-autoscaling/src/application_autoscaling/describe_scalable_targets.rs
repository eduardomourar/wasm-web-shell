use anyhow::{Error, Result};
use aws_sdk_applicationautoscaling::Client;
use aws_sdk_applicationautoscaling::types::ServiceNamespace;
use clap::Args;

/// Arguments for `application-autoscaling describe-scalable-targets`.
#[derive(Debug, Clone, Args)]
pub struct DescribeScalableTargets {
    /// The namespace of the AWS service that provides the resource.
    #[arg(long)]
    pub service_namespace: String,
    /// The identifier of the resource associated with the scalable target.
    #[arg(long)]
    pub resource_ids: Option<Vec<String>>,
    /// The scalable dimension associated with the scalable target.
    #[arg(long)]
    pub scalable_dimension: Option<String>,
}

/// Execute `application-autoscaling describe-scalable-targets`.
pub(crate) async fn describe_scalable_targets(
    client: &Client,
    args: DescribeScalableTargets,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeScalableTargets` operation to AWS SDK");
    let mut req = client
        .describe_scalable_targets()
        .service_namespace(ServiceNamespace::from(args.service_namespace.as_str()));
    if let Some(resource_ids) = args.resource_ids {
        req = req.set_resource_ids(Some(resource_ids));
    }
    if let Some(ref dimension) = args.scalable_dimension {
        req = req.scalable_dimension(dimension.as_str().into());
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
        "scalableTargets": resp.scalable_targets().iter().map(|t| serde_json::json!({
            "serviceNamespace": t.service_namespace().as_str(),
            "resourceId": t.resource_id(),
            "scalableDimension": t.scalable_dimension().as_str(),
            "minCapacity": t.min_capacity(),
            "maxCapacity": t.max_capacity(),
            "roleArn": t.role_arn(),
            "creationTime": t.creation_time().secs(),
        })).collect::<Vec<_>>(),
    }))
}
