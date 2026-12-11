use anyhow::{Error, Result};
use aws_sdk_s3::Client;
use clap::Args;

/// Arguments for `s3api head-object`.
#[derive(Debug, Clone, Args)]
pub struct HeadObject {
    /// The name of the bucket that contains the object.
    #[arg(long)]
    pub bucket: String,
    /// The object key.
    #[arg(long)]
    pub key: String,
    /// To retrieve the checksum, this parameter must be enabled.
    #[arg(long)]
    pub checksum_mode: Option<String>,
    /// The account ID of the expected bucket owner. If the account ID that you provi...
    #[arg(long)]
    pub expected_bucket_owner: Option<String>,
    /// Return the object only if its entity tag (ETag) is the same as the one specif...
    #[arg(long)]
    pub if_match: Option<String>,
    /// Return the object only if its entity tag (ETag) is different from the one spe...
    #[arg(long)]
    pub if_none_match: Option<String>,
    /// Part number of the object being read. This is a positive integer between 1 an...
    #[arg(long)]
    pub part_number: Option<i32>,
    /// HeadObject returns only the metadata for an object. If the Range is satisfiab...
    #[arg(long)]
    pub range: Option<String>,
    /// RequestPayer
    #[arg(long)]
    pub request_payer: Option<String>,
    /// Sets the <code>Cache-Control</code> header of the response.
    #[arg(long)]
    pub response_cache_control: Option<String>,
}

/// Execute `s3api head-object`.
pub(crate) async fn head_object(
    client: &Client,
    args: HeadObject,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `HeadObject` operation to AWS SDK");
    let mut req = client.head_object();
    req = req.bucket(&args.bucket);
    req = req.key(&args.key);
    if let Some(ref val) = args.checksum_mode {
        req = req.checksum_mode(val.as_str().into());
    }
    if let Some(ref val) = args.expected_bucket_owner {
        req = req.expected_bucket_owner(val);
    }
    if let Some(ref val) = args.if_match {
        req = req.if_match(val);
    }
    if let Some(ref val) = args.if_none_match {
        req = req.if_none_match(val);
    }
    if let Some(val) = args.part_number {
        req = req.part_number(val);
    }
    if let Some(ref val) = args.range {
        req = req.range(val);
    }
    if let Some(ref val) = args.request_payer {
        req = req.request_payer(val.as_str().into());
    }
    if let Some(ref val) = args.response_cache_control {
        req = req.response_cache_control(val);
    }
    let resp = req.send().await?;
    Ok(serde_json::json!({
    "acceptRanges": resp.accept_ranges(),
    "archiveStatus": resp.archive_status().map(|v| v.as_str()),
    "bucketKeyEnabled": resp.bucket_key_enabled(),
    "cacheControl": resp.cache_control(),
    "checksumCrc32": resp.checksum_crc32(),
    "checksumCrc32C": resp.checksum_crc32_c(),
    "checksumCrc64Nvme": resp.checksum_crc64_nvme(),
    "checksumMd5": resp.checksum_md5(),
    "checksumSha1": resp.checksum_sha1(),
    "checksumSha256": resp.checksum_sha256(),
    "checksumSha512": resp.checksum_sha512(),
    "checksumType": resp.checksum_type().map(|v| v.as_str()),
    "checksumXxhash128": resp.checksum_xxhash128(),
    "checksumXxhash3": resp.checksum_xxhash3(),
    "checksumXxhash64": resp.checksum_xxhash64(),
    }))
}
