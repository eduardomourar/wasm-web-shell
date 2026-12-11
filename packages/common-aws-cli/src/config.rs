use anyhow::{Error, Result};
use aws_config::{BehaviorVersion, Region, SdkConfig, meta::region::RegionProviderChain};
use aws_credential_types::{
    Credentials, provider::ProvideCredentials, provider::error::CredentialsError,
};
use aws_smithy_wasm::wasi::{WasiHttpClientBuilder, WasiSleep};
use clap::{ArgAction, Args};
use std::time::Duration;

#[derive(Debug, Clone, Args)]
pub struct BaseOpts {
    /// The region to use. Overrides config/env settings.
    #[arg(long, global = true)]
    pub region: Option<String>,

    /// Do not sign requests. Credentials will not be loaded if this argument is provided.
    #[arg(long, global = true, default_value_t = false)]
    pub no_sign_request: bool,

    /// Whether to display additional information.
    #[arg(short = 'v', action = ArgAction::Count, global = true, default_value_t = 0)]
    pub verbose: u8,
}

/// Credentials/region come from each component's own generated WIT bindings
/// (`provide_credentials`/`provide_region`), which are nominally distinct
/// types per crate even though structurally identical. Taking them as plain
/// fn pointers keeps this helper decoupled from any one crate's bindgen
/// output.
#[derive(Debug)]
struct FnCredentialsProvider {
    service_id: Option<String>,
    provide: fn(Option<&str>) -> Result<Credentials, CredentialsError>,
}

impl ProvideCredentials for FnCredentialsProvider {
    fn provide_credentials<'a>(
        &'a self,
    ) -> aws_credential_types::provider::future::ProvideCredentials<'a>
    where
        Self: 'a,
    {
        aws_credential_types::provider::future::ProvideCredentials::ready((self.provide)(
            self.service_id.as_deref(),
        ))
    }

    fn fallback_on_interrupt(&self) -> Option<Credentials> {
        None
    }
}

pub async fn build_config(
    service_id: Option<String>,
    BaseOpts {
        region,
        no_sign_request,
        ..
    }: BaseOpts,
    provide_credentials: fn(Option<&str>) -> Result<Credentials, CredentialsError>,
    provide_region: fn(Option<&str>) -> Option<String>,
) -> Result<SdkConfig, Error> {
    tracing::trace!("Building default client");

    let http_client = WasiHttpClientBuilder::new().build();

    let region_provider = RegionProviderChain::first_try(Region::new(
        provide_region(region.as_deref()).unwrap_or("us-east-1".to_string()),
    ));
    tracing::debug!("AWS client region: {:?}", region_provider.region().await);

    let mut base_config = aws_config::defaults(BehaviorVersion::latest())
        .http_client(http_client)
        .sleep_impl(WasiSleep)
        .timeout_config(
            aws_config::timeout::TimeoutConfig::builder()
                .connect_timeout(Duration::from_secs(30))
                .read_timeout(Duration::from_secs(60))
                .operation_timeout(Duration::from_secs(120))
                .operation_attempt_timeout(Duration::from_secs(90))
                .build(),
        )
        .stalled_stream_protection(
            aws_config::stalled_stream_protection::StalledStreamProtectionConfig::disabled(),
        )
        .region(region_provider);
    base_config = if no_sign_request {
        base_config.no_credentials()
    } else {
        base_config.credentials_provider(FnCredentialsProvider {
            service_id,
            provide: provide_credentials,
        })
    };
    let shared_config = base_config.load().await;

    tracing::debug!("AWS client config: {:?}", shared_config);

    Ok(shared_config)
}

#[cfg(feature = "test-utils")]
impl Default for BaseOpts {
    fn default() -> Self {
        Self {
            region: Some("us-east-2".to_string()),
            no_sign_request: false,
            verbose: 0,
        }
    }
}
