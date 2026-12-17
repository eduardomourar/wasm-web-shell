use anyhow::{Error, Result};
use aws_sdk_sfn::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct ListStateMachines {
    #[arg(long)]
    pub max_results: Option<i32>,
    #[arg(long)]
    pub next_token: Option<String>,
}

pub(crate) async fn list_state_machines(
    client: &Client,
    args: ListStateMachines,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `ListStateMachines` operation to AWS SDK");
    let mut req = client.list_state_machines();
    if let Some(val) = args.max_results {
        req = req.max_results(val);
    }
    if let Some(ref val) = args.next_token {
        req = req.next_token(val);
    }
    let resp = req.send().await.map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "stateMachines": resp.state_machines().iter().map(|v| serde_json::json!({
            "stateMachineArn": v.state_machine_arn(),
            "name": v.name(),
            "type": v.r#type().as_str(),
            "creationDate": v.creation_date().secs(),
        })).collect::<Vec<_>>(),
        "nextToken": resp.next_token(),
    }))
}
