use anyhow::{Error, Result};
use aws_sdk_apigateway::Client;
use clap::Args;

/// Arguments for `apigateway get-rest-apis`.
#[derive(Debug, Clone, Args)]
pub struct GetRestApis {
    /// The maximum number of returned results per page.
    #[arg(long)]
    pub limit: Option<i32>,
    /// The current pagination position in the paged result set.
    #[arg(long)]
    pub position: Option<String>,
}

/// Execute `apigateway get-rest-apis`.
pub(crate) async fn get_rest_apis(
    client: &Client,
    args: GetRestApis,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetRestApis` operation to AWS SDK");
    let mut req = client.get_rest_apis();
    if let Some(val) = args.limit {
        req = req.limit(val);
    }
    if let Some(ref val) = args.position {
        req = req.position(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
        "items": resp.items().iter().map(|v| serde_json::json!({
            "id": v.id(),
            "name": v.name(),
            "description": v.description(),
            "createdDate": v.created_date().map(|t| t.to_string()),
            "version": v.version(),
            "warnings": v.warnings(),
            "binaryMediaTypes": v.binary_media_types(),
            "minimumCompressionSize": v.minimum_compression_size(),
            "apiKeySource": v.api_key_source().map(|e| e.as_str()),
            "endpointConfiguration": v.endpoint_configuration().map(|e| serde_json::json!({
                "types": e.types().iter().map(|t| t.as_str()).collect::<Vec<_>>(),
                "vpcEndpointIds": e.vpc_endpoint_ids(),
            })),
            "disableExecuteApiEndpoint": v.disable_execute_api_endpoint(),
        })).collect::<Vec<_>>(),
        "position": resp.position(),
    }))
}
