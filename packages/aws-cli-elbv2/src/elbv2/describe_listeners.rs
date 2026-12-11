use anyhow::{Error, Result};
use aws_sdk_elasticloadbalancingv2::Client;
use clap::Args;

/// Arguments for `elbv2 describe-listeners`.
#[derive(Debug, Clone, Args)]
pub struct DescribeListeners {
    /// The Amazon Resource Names (ARN) of the listeners.
    #[arg(long)]
    pub listener_arns: Option<Vec<String>>,
    /// The Amazon Resource Name (ARN) of the load balancer.
    #[arg(long)]
    pub load_balancer_arn: Option<String>,
    /// The marker for the next set of results. (You received this marker from a prev...
    #[arg(long)]
    pub marker: Option<String>,
    /// The maximum number of results to return with this call.
    #[arg(long)]
    pub page_size: Option<i32>,
}

/// Execute `elbv2 describe-listeners`.
pub(crate) async fn describe_listeners(
    client: &Client,
    args: DescribeListeners,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeListeners` operation to AWS SDK");
    let mut req = client.describe_listeners();
    if let Some(val) = args.listener_arns {
        req = req.set_listener_arns(Some(val));
    }
    if let Some(ref val) = args.load_balancer_arn {
        req = req.load_balancer_arn(val);
    }
    if let Some(ref val) = args.marker {
        req = req.marker(val);
    }
    if let Some(val) = args.page_size {
        req = req.page_size(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "listeners": resp.listeners().iter().map(|v| serde_json::json!({
    "alpnPolicy": v.alpn_policy().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "certificates": v.certificates().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "defaultActions": v.default_actions().iter().map(|e| format!("{:?}", e)).collect::<Vec<_>>(),
    "listenerArn": v.listener_arn(),
    "loadBalancerArn": v.load_balancer_arn(),
    "port": v.port(),
    "protocol": v.protocol().map(|e| e.as_str()),
    "sslPolicy": v.ssl_policy(),
    })).collect::<Vec<_>>(),
    "nextMarker": resp.next_marker(),
    }))
}
