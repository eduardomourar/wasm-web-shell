use anyhow::{Error, Result};
use aws_sdk_lambda::Client;
use clap::Args;

/// Arguments for `lambda get-function`.
#[derive(Debug, Clone, Args)]
pub struct GetFunction {
    /// The name or ARN of the Lambda function, version, or alias. <p class="title"> ...
    #[arg(long)]
    pub function_name: String,
    /// Specify a version or alias to get details about a published version of the fu...
    #[arg(long)]
    pub qualifier: Option<String>,
}

/// Execute `lambda get-function`.
pub(crate) async fn get_function(
    client: &Client,
    args: GetFunction,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `GetFunction` operation to AWS SDK");
    let mut req = client.get_function();
    req = req.function_name(&args.function_name);
    if let Some(ref val) = args.qualifier {
        req = req.qualifier(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "code": format!("{:#?}", resp.code()),
    "concurrency": format!("{:#?}", resp.concurrency()),
    "configuration": format!("{:#?}", resp.configuration()),
    "tags": format!("{:#?}", resp.tags()),
    "tagsError": format!("{:#?}", resp.tags_error()),
    }))
}
