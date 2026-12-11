use anyhow::{Error, Result};
use aws_sdk_eventbridge::Client;
use clap::Args;

/// Arguments for `events describe-rule`.
#[derive(Debug, Clone, Args)]
pub struct DescribeRule {
    /// The name of the rule.
    #[arg(long)]
    pub name: String,
    /// The name or ARN of the event bus associated with the rule. If you omit this, ...
    #[arg(long)]
    pub event_bus_name: Option<String>,
}

/// Execute `events describe-rule`.
pub(crate) async fn describe_rule(
    client: &Client,
    args: DescribeRule,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeRule` operation to AWS SDK");
    let mut req = client.describe_rule();
    req = req.name(&args.name);
    if let Some(ref val) = args.event_bus_name {
        req = req.event_bus_name(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "arn": resp.arn(),
    "createdBy": resp.created_by(),
    "description": resp.description(),
    "eventBusName": resp.event_bus_name(),
    "eventPattern": resp.event_pattern(),
    "managedBy": resp.managed_by(),
    "name": resp.name(),
    "roleArn": resp.role_arn(),
    "scheduleExpression": resp.schedule_expression(),
    "state": resp.state().map(|v| v.as_str()),
    }))
}
