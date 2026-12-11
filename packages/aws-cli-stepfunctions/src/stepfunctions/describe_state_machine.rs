use anyhow::{Error, Result};
use aws_sdk_sfn::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct DescribeStateMachine {
    #[arg(long)]
    pub state_machine_arn: String,
}

pub(crate) async fn describe_state_machine(
    client: &Client,
    args: DescribeStateMachine,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `DescribeStateMachine` operation to AWS SDK");
    let resp = client
        .describe_state_machine()
        .state_machine_arn(args.state_machine_arn)
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "stateMachineArn": resp.state_machine_arn(),
        "name": resp.name(),
        "status": resp.status().map(|v| v.as_str()),
        "type": resp.r#type().as_str(),
        "roleArn": resp.role_arn(),
        "definition": resp.definition(),
        "creationDate": resp.creation_date().secs(),
    }))
}
