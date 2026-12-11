use anyhow::{Error, Result};
use aws_sdk_cognitoidentityprovider::Client;
use clap::Args;

/// Arguments for `cognito-idp describe-user-pool`.
#[derive(Debug, Clone, Args)]
pub struct DescribeUserPool {
    /// The ID of the user pool you want to describe.
    #[arg(long)]
    pub user_pool_id: String,
}

/// Execute `cognito-idp describe-user-pool`.
pub(crate) async fn describe_user_pool(
    client: &Client,
    args: DescribeUserPool,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeUserPool` operation to AWS SDK");
    let mut req = client.describe_user_pool();
    req = req.user_pool_id(&args.user_pool_id);
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "userPool": format!("{:#?}", resp.user_pool()),
    }))
}
