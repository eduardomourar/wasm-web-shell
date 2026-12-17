use anyhow::{Error, Result};
use aws_sdk_apigatewayv2::Client;
use clap::Args;

/// Arguments for `apigatewayv2 get-api`.
#[derive(Debug, Clone, Args)]
pub struct GetApi {
    /// The API identifier.
    #[arg(long)]
    pub api_id: String,
}

/// Execute `apigatewayv2 get-api`.
pub(crate) async fn get_api(client: &Client, args: GetApi) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetApi` operation to AWS SDK");
    let resp = client.get_api().api_id(args.api_id).send().await?;
    Ok(serde_json::json!({
    "apiId": resp.api_id(),
    "name": resp.name(),
    "description": resp.description(),
    "protocolType": resp.protocol_type().map(|v| v.as_str()),
    "apiEndpoint": resp.api_endpoint(),
    "createdDate": resp.created_date().map(|t| t.secs()),
    "disableExecuteApiEndpoint": resp.disable_execute_api_endpoint(),
    "routeSelectionExpression": resp.route_selection_expression(),
    "version": resp.version(),
    }))
}
