use anyhow::{Error, Result};
use aws_sdk_athena::Client;
use clap::Args;

/// Arguments for `athena get-query-execution`.
#[derive(Debug, Clone, Args)]
pub struct GetQueryExecution {
    /// The unique ID of the query execution.
    #[arg(long)]
    pub query_execution_id: String,
}

/// Execute `athena get-query-execution`.
pub(crate) async fn get_query_execution(
    client: &Client,
    args: GetQueryExecution,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetQueryExecution` operation to AWS SDK");
    let resp = client
        .get_query_execution()
        .query_execution_id(args.query_execution_id)
        .send()
        .await?;
    let query_execution = resp.query_execution();
    let status = query_execution.and_then(|v| v.status());
    Ok(serde_json::json!({
    "queryExecution": {
    "queryExecutionId": query_execution.and_then(|v| v.query_execution_id()),
    "query": query_execution.and_then(|v| v.query()),
    "statementType": query_execution.and_then(|v| v.statement_type()).map(|e| e.as_str()),
    "workGroup": query_execution.and_then(|v| v.work_group()),
    "status": {
    "state": status.and_then(|v| v.state()).map(|e| e.as_str()),
    "stateChangeReason": status.and_then(|v| v.state_change_reason()),
    "submissionDateTime": status.and_then(|v| v.submission_date_time()).map(|t| t.secs()),
    "completionDateTime": status.and_then(|v| v.completion_date_time()).map(|t| t.secs()),
    },
    },
    }))
}
