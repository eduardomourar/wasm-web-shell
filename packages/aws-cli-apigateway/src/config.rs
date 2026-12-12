use anyhow::{Error, Result};
use aws_config::SdkConfig;
use aws_credential_types::attributes::AccountId;
use common_aws_cli::BaseOpts;
use std::time::{Duration, UNIX_EPOCH};

use crate::bindings::component::providers_adapter::providers::{
    Credentials, CredentialsError, provide_credentials, provide_region,
};

const HOST_CREDENTIALS: &str = "Host";

impl From<Credentials> for aws_credential_types::Credentials {
    fn from(val: Credentials) -> Self {
        let mut builder = aws_credential_types::Credentials::builder()
            .access_key_id(&val.access_key_id)
            .secret_access_key(&val.secret_access_key)
            .provider_name(HOST_CREDENTIALS);
        builder.set_session_token(val.session_token);
        builder.set_expiry(
            val.expires_after
                .map(|v| UNIX_EPOCH + Duration::from_secs(v)),
        );
        builder.set_account_id(val.account_id.map(AccountId::from));
        builder.build()
    }
}

impl From<CredentialsError> for aws_credential_types::provider::error::CredentialsError {
    fn from(val: CredentialsError) -> Self {
        match val {
            CredentialsError::CredentialsNotLoaded => {
                aws_credential_types::provider::error::CredentialsError::not_loaded(val)
            }
            CredentialsError::ProviderTimedOut(timeout) => {
                aws_credential_types::provider::error::CredentialsError::provider_timed_out(
                    Duration::from_secs(timeout.duration),
                )
            }
            CredentialsError::InvalidConfiguration => {
                aws_credential_types::provider::error::CredentialsError::invalid_configuration(val)
            }
            CredentialsError::ProviderError => {
                aws_credential_types::provider::error::CredentialsError::provider_error(val)
            }
            CredentialsError::Unhandled => {
                aws_credential_types::provider::error::CredentialsError::unhandled(val)
            }
        }
    }
}

fn provide_credentials_converted(
    service_id: Option<&str>,
) -> Result<
    aws_credential_types::Credentials,
    aws_credential_types::provider::error::CredentialsError,
> {
    provide_credentials(service_id)
        .map(Into::into)
        .map_err(Into::into)
}

pub(crate) async fn build_config(
    service_id: Option<String>,
    base_opts: BaseOpts,
) -> Result<SdkConfig, Error> {
    common_aws_cli::build_config(
        service_id,
        base_opts,
        provide_credentials_converted,
        provide_region,
    )
    .await
}
