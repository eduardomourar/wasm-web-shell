use anyhow::{Error, Result};
use aws_sdk_ecs::Client;
use clap::Args;

/// Arguments for `ecs describe-clusters`.
#[derive(Debug, Clone, Args)]
pub struct DescribeClusters {
    /// A list of up to 100 cluster names or full cluster Amazon Resource Name (ARN) ...
    #[arg(long)]
    pub clusters: Option<Vec<String>>,
    /// Determines whether to include additional information about the clusters in th...
    #[arg(long)]
    pub include: Option<Vec<String>>,
}

/// Execute `ecs describe-clusters`.
pub(crate) async fn describe_clusters(
    client: &Client,
    args: DescribeClusters,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeClusters` operation to AWS SDK");
    let mut req = client.describe_clusters();
    if let Some(val) = args.clusters {
        req = req.set_clusters(Some(val));
    }
    if let Some(val) = args.include {
        req = req.set_include(Some(val.into_iter().map(|s| s.as_str().into()).collect()));
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "clusters": resp.clusters().iter().map(|v| serde_json::json!({
    "activeServicesCount": v.active_services_count(),
    "attachments": v.attachments().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "attachmentsStatus": v.attachments_status(),
    "capacityProviders": v.capacity_providers().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "clusterArn": v.cluster_arn(),
    "clusterName": v.cluster_name(),
    "defaultCapacityProviderStrategy": v.default_capacity_provider_strategy().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "pendingTasksCount": v.pending_tasks_count(),
    "registeredContainerInstancesCount": v.registered_container_instances_count(),
    "runningTasksCount": v.running_tasks_count(),
    "settings": v.settings().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "statistics": v.statistics().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "status": v.status(),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    })).collect::<Vec<_>>(),
    "failures": resp.failures().iter().map(|v| serde_json::json!({
    "arn": v.arn(),
    "detail": v.detail(),
    "reason": v.reason(),
    })).collect::<Vec<_>>(),
    }))
}
