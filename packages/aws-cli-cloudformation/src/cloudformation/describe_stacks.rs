use anyhow::{Error, Result};
use aws_sdk_cloudformation::Client;
use clap::Args;

/// Arguments for `cloudformation describe-stacks`.
#[derive(Debug, Clone, Args)]
pub struct DescribeStacks {
    /// The name or the unique stack ID that's associated with the stack.
    #[arg(long)]
    pub stack_name: Option<String>,
}

/// Execute `cloudformation describe-stacks`.
pub(crate) async fn describe_stacks(
    client: &Client,
    args: DescribeStacks,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeStacks` operation to AWS SDK");
    let req = client.describe_stacks().set_stack_name(args.stack_name);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "stacks": resp.stacks().iter().map(|v| serde_json::json!({
    "stackId": v.stack_id(),
    "stackName": v.stack_name(),
    "description": v.description(),
    "parameters": v.parameters().iter().map(|p| serde_json::json!({
    "parameterKey": p.parameter_key(),
    "parameterValue": p.parameter_value(),
    })).collect::<Vec<_>>(),
    "creationTime": v.creation_time().map(|d| d.secs()),
    "lastUpdatedTime": v.last_updated_time().map(|d| d.secs()),
    "stackStatus": v.stack_status().map(|s| s.as_str()),
    "stackStatusReason": v.stack_status_reason(),
    "disableRollback": v.disable_rollback(),
    "outputs": v.outputs().iter().map(|o| serde_json::json!({
    "outputKey": o.output_key(),
    "outputValue": o.output_value(),
    "description": o.description(),
    })).collect::<Vec<_>>(),
    "tags": v.tags().iter().map(|t| serde_json::json!({
    "key": t.key(),
    "value": t.value(),
    })).collect::<Vec<_>>(),
    "roleArn": v.role_arn(),
    "enableTerminationProtection": v.enable_termination_protection(),
    })).collect::<Vec<_>>(),
    }))
}
