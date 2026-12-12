use anyhow::{Error, Result};
use aws_sdk_ses::Client;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct GetIdentityVerificationAttributes {
    #[arg(long, required = true, num_args = 1..)]
    pub identities: Vec<String>,
}

pub(crate) async fn get_identity_verification_attributes(
    client: &Client,
    args: GetIdentityVerificationAttributes,
) -> Result<serde_json::Value, Error> {
    tracing::trace!("Preparing GetIdentityVerificationAttributes operation to AWS SDK");
    let operation = client
        .get_identity_verification_attributes()
        .set_identities(Some(args.identities));

    let resp = operation.send().await.map_err(anyhow::Error::from)?;
    let attributes = resp
        .verification_attributes()
        .iter()
        .map(|(identity, attrs)| {
            (
                identity.clone(),
                serde_json::json!({
                    "verificationStatus": attrs.verification_status().as_str(),
                    "verificationToken": attrs.verification_token(),
                }),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();

    Ok(serde_json::json!({
        "verificationAttributes": attributes,
    }))
}
