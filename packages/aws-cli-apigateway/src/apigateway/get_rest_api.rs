use anyhow::{Error, Result};
use aws_sdk_apigateway::Client;
use clap::Args;

/// Arguments for `apigateway get-rest-api`.
#[derive(Debug, Clone, Args)]
pub struct GetRestApi {
    /// The string identifier of the associated RestApi.
    #[arg(long, required = true)]
    pub rest_api_id: String,
}

/// Execute `apigateway get-rest-api`.
pub(crate) async fn get_rest_api(
    client: &Client,
    args: GetRestApi,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetRestApi` operation to AWS SDK");
    let resp = client
        .get_rest_api()
        .rest_api_id(args.rest_api_id)
        .send()
        .await?;
    Ok(serde_json::json!({
        "id": resp.id(),
        "name": resp.name(),
        "description": resp.description(),
        "createdDate": resp.created_date().map(|t| t.to_string()),
        "version": resp.version(),
        "warnings": resp.warnings(),
        "binaryMediaTypes": resp.binary_media_types(),
        "minimumCompressionSize": resp.minimum_compression_size(),
        "apiKeySource": resp.api_key_source().map(|e| e.as_str()),
        "endpointConfiguration": resp.endpoint_configuration().map(|e| serde_json::json!({
            "types": e.types().iter().map(|t| t.as_str()).collect::<Vec<_>>(),
            "vpcEndpointIds": e.vpc_endpoint_ids(),
        })),
        "disableExecuteApiEndpoint": resp.disable_execute_api_endpoint(),
    }))
}
