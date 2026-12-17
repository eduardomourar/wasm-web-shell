use anyhow::{Error, Result};
use aws_sdk_ecs::Client;
use clap::Args;

/// Arguments for `ecs describe-services`.
#[derive(Debug, Clone, Args)]
pub struct DescribeServices {
    /// A list of services to describe. You may specify up to 10 services to describe...
    #[arg(long)]
    pub services: Vec<String>,
    /// The short name or full Amazon Resource Name (ARN)the cluster that hosts the s...
    #[arg(long)]
    pub cluster: Option<String>,
    /// Determines whether you want to see the resource tags for the service. If <cod...
    #[arg(long)]
    pub include: Option<Vec<String>>,
}

/// Execute `ecs describe-services`.
pub(crate) async fn describe_services(
    client: &Client,
    args: DescribeServices,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeServices` operation to AWS SDK");
    let mut req = client.describe_services();
    req = req.set_services(Some(args.services));
    if let Some(ref val) = args.cluster {
        req = req.cluster(val);
    }
    if let Some(val) = args.include {
        req = req.set_include(Some(val.into_iter().map(|s| s.as_str().into()).collect()));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "failures": resp.failures().iter().map(|v| serde_json::json!({
    "arn": v.arn(),
    "detail": v.detail(),
    "reason": v.reason(),
    })).collect::<Vec<_>>(),
    "services": resp.services().iter().map(|v| serde_json::json!({
    "availabilityZoneRebalancing": v.availability_zone_rebalancing().map(|e| e.as_str()),
    "capacityProviderStrategy": v.capacity_provider_strategy().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "clusterArn": v.cluster_arn(),
    "createdAt": v.created_at().map(|t| t.to_string()),
    "createdBy": v.created_by(),
    "currentServiceDeployment": v.current_service_deployment(),
    "currentServiceRevisions": v.current_service_revisions().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "deployments": v.deployments().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "desiredCount": v.desired_count(),
    "enableEcsManagedTags": v.enable_ecs_managed_tags(),
    "enableExecuteCommand": v.enable_execute_command(),
    "events": v.events().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "healthCheckGracePeriodSeconds": v.health_check_grace_period_seconds(),
    "launchType": v.launch_type().map(|e| e.as_str()),
    "loadBalancers": v.load_balancers().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "pendingCount": v.pending_count(),
    "placementConstraints": v.placement_constraints().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "placementStrategy": v.placement_strategy().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "platformFamily": v.platform_family(),
    "platformVersion": v.platform_version(),
    "propagateTags": v.propagate_tags().map(|e| e.as_str()),
    "resourceManagementType": v.resource_management_type().map(|e| e.as_str()),
    "roleArn": v.role_arn(),
    "runningCount": v.running_count(),
    "schedulingStrategy": v.scheduling_strategy().map(|e| e.as_str()),
    "serviceArn": v.service_arn(),
    "serviceName": v.service_name(),
    "serviceRegistries": v.service_registries().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "status": v.status(),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "taskDefinition": v.task_definition(),
    "taskSets": v.task_sets().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    }))
}
