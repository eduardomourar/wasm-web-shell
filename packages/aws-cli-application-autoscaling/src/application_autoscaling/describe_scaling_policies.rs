use anyhow::{Error, Result};
use aws_sdk_applicationautoscaling::Client;
use aws_sdk_applicationautoscaling::types::ServiceNamespace;
use clap::Args;

/// Arguments for `application-autoscaling describe-scaling-policies`.
#[derive(Debug, Clone, Args)]
pub struct DescribeScalingPolicies {
    /// The namespace of the AWS service that provides the resource.
    #[arg(long)]
    pub service_namespace: String,
    /// The identifier of the resource associated with the scaling policy.
    #[arg(long)]
    pub resource_id: Option<String>,
    /// The scalable dimension associated with the scaling policy.
    #[arg(long)]
    pub scalable_dimension: Option<String>,
    /// The names of the scaling policies to describe.
    #[arg(long)]
    pub policy_names: Option<Vec<String>>,
}

/// Execute `application-autoscaling describe-scaling-policies`.
pub(crate) async fn describe_scaling_policies(
    client: &Client,
    args: DescribeScalingPolicies,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeScalingPolicies` operation to AWS SDK");
    let mut req = client
        .describe_scaling_policies()
        .service_namespace(ServiceNamespace::from(args.service_namespace.as_str()));
    if let Some(policy_names) = args.policy_names {
        req = req.set_policy_names(Some(policy_names));
    }
    if let Some(ref resource_id) = args.resource_id {
        req = req.resource_id(resource_id.as_str());
    }
    if let Some(ref dimension) = args.scalable_dimension {
        req = req.scalable_dimension(dimension.as_str().into());
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
        "scalingPolicies": resp.scaling_policies().iter().map(|p| serde_json::json!({
            "policyArn": p.policy_arn(),
            "policyName": p.policy_name(),
            "serviceNamespace": p.service_namespace().as_str(),
            "resourceId": p.resource_id(),
            "scalableDimension": p.scalable_dimension().as_str(),
            "policyType": p.policy_type().as_str(),
            "creationTime": p.creation_time().secs(),
        })).collect::<Vec<_>>(),
    }))
}
