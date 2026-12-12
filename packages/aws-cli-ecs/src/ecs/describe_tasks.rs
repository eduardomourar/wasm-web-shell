use anyhow::{Error, Result};
use aws_sdk_ecs::Client;
use clap::Args;

/// Arguments for `ecs describe-tasks`.
#[derive(Debug, Clone, Args)]
pub struct DescribeTasks {
    /// A list of up to 100 task IDs or full ARN entries.
    #[arg(long)]
    pub tasks: Vec<String>,
    /// The short name or full Amazon Resource Name (ARN) of the cluster that hosts t...
    #[arg(long)]
    pub cluster: Option<String>,
    /// Specifies whether you want to see the resource tags for the task. If <code>TA...
    #[arg(long)]
    pub include: Option<Vec<String>>,
}

/// Execute `ecs describe-tasks`.
pub(crate) async fn describe_tasks(
    client: &Client,
    args: DescribeTasks,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeTasks` operation to AWS SDK");
    let mut req = client.describe_tasks();
    req = req.set_tasks(Some(args.tasks));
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
    "tasks": resp.tasks().iter().map(|v| serde_json::json!({
    "attachments": v.attachments().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "attributes": v.attributes().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "availabilityZone": v.availability_zone(),
    "capacityProviderName": v.capacity_provider_name(),
    "clusterArn": v.cluster_arn(),
    "connectivity": v.connectivity().map(|e| e.as_str()),
    "connectivityAt": v.connectivity_at().map(|t| t.to_string()),
    "containerInstanceArn": v.container_instance_arn(),
    "containers": v.containers().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "cpu": v.cpu(),
    "createdAt": v.created_at().map(|t| t.to_string()),
    "desiredStatus": v.desired_status(),
    "enableExecuteCommand": v.enable_execute_command(),
    "executionStoppedAt": v.execution_stopped_at().map(|t| t.to_string()),
    "group": v.group(),
    "healthStatus": v.health_status().map(|e| e.as_str()),
    "inferenceAccelerators": v.inference_accelerators().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "lastStatus": v.last_status(),
    "launchType": v.launch_type().map(|e| e.as_str()),
    "memory": v.memory(),
    "platformFamily": v.platform_family(),
    "platformVersion": v.platform_version(),
    "pullStartedAt": v.pull_started_at().map(|t| t.to_string()),
    "pullStoppedAt": v.pull_stopped_at().map(|t| t.to_string()),
    "startedAt": v.started_at().map(|t| t.to_string()),
    "startedBy": v.started_by(),
    "stopCode": v.stop_code().map(|e| e.as_str()),
    "stoppedAt": v.stopped_at().map(|t| t.to_string()),
    "stoppedReason": v.stopped_reason(),
    "stoppingAt": v.stopping_at().map(|t| t.to_string()),
    "tags": v.tags().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "taskArn": v.task_arn(),
    "taskDefinitionArn": v.task_definition_arn(),
    "version": v.version(),
    })).collect::<Vec<_>>(),
    }))
}
