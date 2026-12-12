//! Integration tests that run the composed AWS CLI against the AWS emulator.
//!
//! See <https://xsavikx.github.io/aws-emulator-docker/>. The emulator environment comes from
//! `AWS_ENDPOINT_URL`, `AWS_CA_BUNDLE` and `AWS_SHARED_CREDENTIALS_FILE`. Run `make test-integration`
//! locally. CI uses `xSAVIKx/run-aws-emulator`. The host `aws` CLI creates the test resources,
//! because the composed CLI has no create commands.
mod common;

use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

struct Emulator {
    envs: Vec<(String, String)>,
}

fn required_var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| {
        panic!("{name} is not set. Start the AWS emulator and export its environment first.")
    })
}

fn credential(contents: &str, key: &str) -> String {
    contents
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, value)| value.trim().to_string())
        .unwrap_or_else(|| panic!("{key} not found in the emulator credentials file"))
}

fn emulator() -> &'static Emulator {
    static EMULATOR: OnceLock<Emulator> = OnceLock::new();
    EMULATOR.get_or_init(|| {
        let credentials_path = PathBuf::from(required_var("AWS_SHARED_CREDENTIALS_FILE"));
        let credentials = std::fs::read_to_string(&credentials_path)
            .unwrap_or_else(|e| panic!("Cannot read {}: {e}", credentials_path.display()));
        let region = std::env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string());
        let envs = vec![
            ("AWS_ENDPOINT_URL".into(), required_var("AWS_ENDPOINT_URL")),
            ("AWS_CA_BUNDLE".into(), required_var("AWS_CA_BUNDLE")),
            (
                "AWS_ACCESS_KEY_ID".into(),
                credential(&credentials, "aws_access_key_id"),
            ),
            (
                "AWS_SECRET_ACCESS_KEY".into(),
                credential(&credentials, "aws_secret_access_key"),
            ),
            ("AWS_REGION".into(), region.clone()),
            ("AWS_DEFAULT_REGION".into(), region),
            ("AWS_DISABLE_HOST_PREFIX_INJECTION".into(), "true".into()),
            ("AWS_EC2_METADATA_DISABLED".into(), "true".into()),
            ("WASI_ENGINE_FORWARD_AWS_ENV".into(), "1".into()),
            // Some services in LIST_COMMANDS aren't fully supported by the emulator; the SDK's
            // default of 3 retries with exponential backoff turns each such call into many
            // seconds of wasted waiting. Fail fast instead - a real failure is still a failure.
            ("AWS_MAX_ATTEMPTS".into(), "1".into()),
        ];
        Emulator { envs }
    })
}

/// Runs the composed AWS CLI against the emulator.
fn cli(args: &[&str]) -> Output {
    common::wasi_engine_run(args, &emulator().envs)
}

/// Runs the host AWS CLI against the emulator to create and delete test resources.
fn host_aws(args: &[&str]) -> Output {
    Command::new("aws")
        .args(args)
        .env_remove("AWS_PROFILE")
        .env_remove("AWS_SESSION_TOKEN")
        .envs(emulator().envs.iter().map(|(k, v)| (k, v)))
        .output()
        .expect("The host `aws` CLI is required to prepare emulator resources")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "Command failed.\nstdout: {}\nstderr: {}",
        stdout(output),
        stderr(output)
    );
}

/// Extracts the value of a top-level JSON string field from `aws` CLI output,
/// e.g. `json_value(output, "KeyId")` for `{"KeyId": "abc123", ...}`.
fn json_value(text: &str, key: &str) -> String {
    let tokens: Vec<&str> = text.split('"').collect();
    let idx = tokens
        .iter()
        .position(|t| *t == key)
        .unwrap_or_else(|| panic!("{key:?} not found in: {text}"));
    tokens[idx + 2].to_string()
}

fn unique_name(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{prefix}-{}-{}", std::process::id(), nanos % 1_000_000_000)
}

/// A resource created with the host CLI that is removed when the test ends.
struct Resource {
    cleanup: Vec<String>,
}

impl Resource {
    fn create(create: &[&str], cleanup: &[&str]) -> Self {
        assert_success(&host_aws(create));
        Self {
            cleanup: cleanup.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        let args: Vec<&str> = self.cleanup.iter().map(String::as_str).collect();
        host_aws(&args);
    }
}

#[test]
fn emulator_sts_get_caller_identity() {
    let output = cli(&["sts", "get-caller-identity"]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("\"account\": \"000000000000\""),
        "Unexpected stdout: {}",
        stdout(&output)
    );
}

#[test]
fn emulator_s3_round_trip() {
    let bucket = unique_name("wws-s3");
    let _bucket = Resource::create(
        &["s3api", "create-bucket", "--bucket", &bucket],
        &["s3", "rb", &format!("s3://{bucket}"), "--force"],
    );
    let upload_source = format!("/tmp/{bucket}-upload.txt");
    let download_target = format!("/tmp/{bucket}-download.txt");
    std::fs::write(&upload_source, "emulator round trip\n").unwrap();
    let object_uri = format!("s3://{bucket}/dir/object.txt");

    let upload = cli(&["s3", "cp", &upload_source, &object_uri]);
    assert_success(&upload);
    assert!(stdout(&upload).contains("upload:"), "{}", stdout(&upload));

    let listing = cli(&["s3", "ls", &format!("s3://{bucket}/dir/")]);
    assert_success(&listing);
    assert!(
        stdout(&listing).contains("object.txt"),
        "{}",
        stdout(&listing)
    );

    let objects = cli(&["s3api", "list-objects", "--bucket", &bucket]);
    assert_success(&objects);
    assert!(
        stdout(&objects).contains("\"key\": \"dir/object.txt\""),
        "{}",
        stdout(&objects)
    );

    let download = cli(&["s3", "cp", &object_uri, &download_target]);
    assert_success(&download);
    assert_eq!(
        std::fs::read_to_string(&download_target).unwrap(),
        "emulator round trip\n"
    );

    let remove = cli(&["s3", "rm", &object_uri]);
    assert_success(&remove);
    let after = cli(&["s3api", "list-objects", "--bucket", &bucket]);
    assert_success(&after);
    assert!(!stdout(&after).contains("object.txt"), "{}", stdout(&after));

    std::fs::remove_file(&upload_source).ok();
    std::fs::remove_file(&download_target).ok();
}

#[test]
fn emulator_s3api_list_buckets() {
    let bucket = unique_name("wws-buckets");
    let _bucket = Resource::create(
        &["s3api", "create-bucket", "--bucket", &bucket],
        &["s3api", "delete-bucket", "--bucket", &bucket],
    );
    let output = cli(&["s3api", "list-buckets"]);
    assert_success(&output);
    assert!(
        stdout(&output).contains(&format!("\"name\": \"{bucket}\"")),
        "{}",
        stdout(&output)
    );
}

#[test]
fn emulator_dynamodb_list_tables() {
    let table = unique_name("wws-table");
    let _table = Resource::create(
        &[
            "dynamodb",
            "create-table",
            "--table-name",
            &table,
            "--attribute-definitions",
            "AttributeName=id,AttributeType=S",
            "--key-schema",
            "AttributeName=id,KeyType=HASH",
            "--billing-mode",
            "PAY_PER_REQUEST",
        ],
        &["dynamodb", "delete-table", "--table-name", &table],
    );
    let output = cli(&["dynamodb", "list-tables"]);
    assert_success(&output);
    assert!(stdout(&output).contains(&table), "{}", stdout(&output));
}

#[test]
fn emulator_sqs_list_queues() {
    let queue = unique_name("wws-queue");
    let queue_url = {
        let output = host_aws(&["sqs", "create-queue", "--queue-name", &queue]);
        assert_success(&output);
        stdout(&output)
            .split('"')
            .find(|part| part.starts_with("http"))
            .expect("queue URL in create-queue output")
            .to_string()
    };
    let _queue = Resource {
        cleanup: vec![
            "sqs".into(),
            "delete-queue".into(),
            "--queue-url".into(),
            queue_url,
        ],
    };
    let output = cli(&["sqs", "list-queues"]);
    assert_success(&output);
    assert!(stdout(&output).contains(&queue), "{}", stdout(&output));
}

#[test]
fn emulator_sns_list_topics() {
    let topic = unique_name("wws-topic");
    let output = host_aws(&["sns", "create-topic", "--name", &topic]);
    assert_success(&output);
    let topic_arn = stdout(&output)
        .split('"')
        .find(|part| part.starts_with("arn:"))
        .expect("topic ARN in create-topic output")
        .to_string();
    let _topic = Resource {
        cleanup: vec![
            "sns".into(),
            "delete-topic".into(),
            "--topic-arn".into(),
            topic_arn,
        ],
    };
    let listing = cli(&["sns", "list-topics"]);
    assert_success(&listing);
    assert!(stdout(&listing).contains(&topic), "{}", stdout(&listing));
}

#[test]
fn emulator_secretsmanager_list_secrets() {
    let secret = unique_name("wws-secret");
    let _secret = Resource::create(
        &[
            "secretsmanager",
            "create-secret",
            "--name",
            &secret,
            "--secret-string",
            "value",
        ],
        &[
            "secretsmanager",
            "delete-secret",
            "--secret-id",
            &secret,
            "--force-delete-without-recovery",
        ],
    );
    let output = cli(&["secretsmanager", "list-secrets"]);
    assert_success(&output);
    assert!(stdout(&output).contains(&secret), "{}", stdout(&output));
}

/// Every list or describe command that works without prior resources, with the top-level
/// JSON key that its output must contain.
const LIST_COMMANDS: &[(&[&str], &str)] = &[
    (&["acm", "list-certificates"], "certificateSummaryList"),
    (&["apigateway", "get-rest-apis"], "items"),
    (&["apigatewayv2", "get-apis"], "items"),
    (&["appconfig", "list-applications"], "items"),
    (
        &[
            "application-autoscaling",
            "describe-scalable-targets",
            "--service-namespace",
            "ecs",
        ],
        "scalableTargets",
    ),
    (
        &[
            "application-autoscaling",
            "describe-scaling-policies",
            "--service-namespace",
            "ecs",
        ],
        "scalingPolicies",
    ),
    (&["athena", "list-work-groups"], "workGroups"),
    (&["cloudformation", "list-stacks"], "stackSummaries"),
    (&["cloudformation", "describe-stacks"], "stacks"),
    (&["cloudfront", "list-distributions"], "distributionList"),
    (&["cloudtrail", "lookup-events"], "events"),
    (&["cloudtrail", "describe-trails"], "trailList"),
    (&["cloudwatch", "list-metrics"], "metrics"),
    (&["cloudwatch", "describe-alarms"], "metricAlarms"),
    (&["cloudwatch", "list-dashboards"], "dashboardEntries"),
    (
        &["cognito-idp", "list-user-pools", "--max-results", "10"],
        "userPools",
    ),
    (&["configservice", "describe-config-rules"], "configRules"),
    (
        &["configservice", "describe-configuration-recorders"],
        "configurationRecorders",
    ),
    (&["dsql", "list-clusters"], "clusters"),
    (&["dynamodb", "list-tables"], "tableNames"),
    (&["ec2", "describe-instances"], "reservations"),
    (&["ec2", "describe-vpcs"], "vpcs"),
    (&["ec2", "describe-subnets"], "subnets"),
    (&["ec2", "describe-security-groups"], "securityGroups"),
    (&["ec2", "describe-images"], "images"),
    (&["ec2", "describe-key-pairs"], "keyPairs"),
    (&["ecr", "describe-repositories"], "repositories"),
    (&["ecs", "list-clusters"], "clusterArns"),
    (&["ecs", "describe-clusters"], "clusters"),
    (&["efs", "describe-file-systems"], "fileSystems"),
    (&["efs", "describe-access-points"], "accessPoints"),
    (&["eks", "list-clusters"], "clusters"),
    (&["elasticache", "describe-cache-clusters"], "cacheClusters"),
    (
        &["elasticache", "describe-replication-groups"],
        "replicationGroups",
    ),
    (&["elbv2", "describe-load-balancers"], "loadBalancers"),
    (&["elbv2", "describe-target-groups"], "targetGroups"),
    (&["events", "list-rules"], "rules"),
    (
        &["glacier", "list-vaults", "--account-id", "-"],
        "vaultList",
    ),
    (&["iam", "list-users"], "users"),
    (&["iam", "list-roles"], "roles"),
    (&["iam", "list-policies"], "policies"),
    (&["iam", "get-user"], "user"),
    (&["kinesis", "list-streams"], "streamNames"),
    (&["kms", "list-keys"], "keys"),
    (&["lambda", "list-functions"], "functions"),
    (&["logs", "list-log-groups"], "logGroups"),
    (&["opensearch", "list-domain-names"], "domainNames"),
    (&["payment-cryptography", "list-keys"], "keys"),
    (&["rds", "describe-db-instances"], "dbInstances"),
    (&["rds", "describe-db-clusters"], "dbClusters"),
    (&["redshift", "describe-clusters"], "clusters"),
    (&["redshift", "describe-cluster-snapshots"], "snapshots"),
    (&["route53", "list-hosted-zones"], "hostedZones"),
    (&["s3api", "list-buckets"], "buckets"),
    (&["sagemaker", "list-models"], "models"),
    (&["sagemaker", "list-endpoints"], "endpoints"),
    (&["scheduler", "list-schedules"], "schedules"),
    (&["secretsmanager", "list-secrets"], "secretList"),
    (&["ses", "list-identities"], "identities"),
    (&["sns", "list-subscriptions"], "subscriptions"),
    (&["sns", "list-topics"], "topics"),
    (&["sqs", "list-queues"], "queueUrls"),
    (
        &["ssm", "get-parameters-by-path", "--path", "/"],
        "parameters",
    ),
    (&["stepfunctions", "list-state-machines"], "stateMachines"),
];

/// Picks a pseudo-random subset of `LIST_COMMANDS` when `INTEGRATION_TEST_SAMPLE` is set to
/// a fraction below 1 (e.g. "0.4"), so PR runs can cover a smaller, varying slice instead of
/// every service every time. Unset, unparsable, or >= 1 means run all of them (used on
/// pushes to main). The shuffle uses `RandomState`'s own per-process random seed rather than
/// pulling in a `rand` dependency just for this.
fn sampled_list_commands() -> Vec<&'static (&'static [&'static str], &'static str)> {
    let frac = std::env::var("INTEGRATION_TEST_SAMPLE")
        .ok()
        .and_then(|raw| raw.parse::<f64>().ok())
        .filter(|frac| *frac < 1.0);
    let Some(frac) = frac else {
        return LIST_COMMANDS.iter().collect();
    };
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hash, Hasher};
    let keyer = RandomState::new();
    let mut scored: Vec<_> = LIST_COMMANDS
        .iter()
        .map(|entry| {
            let mut hasher = keyer.build_hasher();
            entry.0.hash(&mut hasher);
            (hasher.finish(), entry)
        })
        .collect();
    scored.sort_by_key(|(score, _)| *score);
    let take = ((LIST_COMMANDS.len() as f64 * frac.max(0.0)).ceil() as usize).max(1);
    scored.into_iter().take(take).map(|(_, entry)| entry).collect()
}

#[test]
fn emulator_list_commands() {
    let commands = sampled_list_commands();
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let next = AtomicUsize::new(0);
    let failures: Mutex<Vec<String>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((args, key)) = commands.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let output = cli(args);
                    let out = stdout(&output);
                    if !output.status.success() || !out.contains(&format!("\"{key}\":")) {
                        failures.lock().unwrap().push(format!(
                            "`{}` expected key {key:?}\n  stdout: {out}\n  stderr: {}",
                            args.join(" "),
                            stderr(&output)
                        ));
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    assert!(
        failures.is_empty(),
        "{} list command(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn emulator_ecs_list_services_and_tasks() {
    let cluster = unique_name("wws-cluster");
    let _cluster = Resource::create(
        &["ecs", "create-cluster", "--cluster-name", &cluster],
        &["ecs", "delete-cluster", "--cluster", &cluster],
    );
    let clusters = cli(&["ecs", "list-clusters"]);
    assert_success(&clusters);
    assert!(
        stdout(&clusters).contains(&cluster),
        "{}",
        stdout(&clusters)
    );
    for (command, key) in [("list-services", "serviceArns"), ("list-tasks", "taskArns")] {
        let output = cli(&["ecs", command, "--cluster", &cluster]);
        assert_success(&output);
        assert!(
            stdout(&output).contains(&format!("\"{key}\":")),
            "{}",
            stdout(&output)
        );
    }
}

/// The remaining tests cover get-by-id operations, each needing a resource the host `aws`
/// CLI creates first.

#[test]
fn emulator_kms_describe_key() {
    let output = host_aws(&["kms", "create-key", "--description", "wws-test-key"]);
    assert_success(&output);
    let key_id = json_value(&stdout(&output), "KeyId");
    let _key = Resource {
        cleanup: vec![
            "kms".into(),
            "schedule-key-deletion".into(),
            "--key-id".into(),
            key_id.clone(),
            "--pending-window-in-days".into(),
            "7".into(),
        ],
    };
    let described = cli(&["kms", "describe-key", "--key-id", &key_id]);
    assert_success(&described);
    assert!(
        stdout(&described).contains(&key_id),
        "{}",
        stdout(&described)
    );
}

#[test]
fn emulator_sqs_get_queue_attributes() {
    let queue = unique_name("wws-queue-attrs");
    let queue_url = {
        let output = host_aws(&["sqs", "create-queue", "--queue-name", &queue]);
        assert_success(&output);
        stdout(&output)
            .split('"')
            .find(|part| part.starts_with("http"))
            .expect("queue URL in create-queue output")
            .to_string()
    };
    let _queue = Resource {
        cleanup: vec![
            "sqs".into(),
            "delete-queue".into(),
            "--queue-url".into(),
            queue_url.clone(),
        ],
    };
    let output = cli(&["sqs", "get-queue-attributes", "--queue-url", &queue_url]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("\"attributes\":"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn emulator_sns_get_topic_attributes() {
    let topic = unique_name("wws-topic-attrs");
    let output = host_aws(&["sns", "create-topic", "--name", &topic]);
    assert_success(&output);
    let topic_arn = stdout(&output)
        .split('"')
        .find(|part| part.starts_with("arn:"))
        .expect("topic ARN in create-topic output")
        .to_string();
    let _topic = Resource {
        cleanup: vec![
            "sns".into(),
            "delete-topic".into(),
            "--topic-arn".into(),
            topic_arn.clone(),
        ],
    };
    let output = cli(&["sns", "get-topic-attributes", "--topic-arn", &topic_arn]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("\"attributes\":"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn emulator_secretsmanager_describe_secret() {
    let secret = unique_name("wws-secret-describe");
    let _secret = Resource::create(
        &[
            "secretsmanager",
            "create-secret",
            "--name",
            &secret,
            "--secret-string",
            "value",
        ],
        &[
            "secretsmanager",
            "delete-secret",
            "--secret-id",
            &secret,
            "--force-delete-without-recovery",
        ],
    );
    let output = cli(&["secretsmanager", "describe-secret", "--secret-id", &secret]);
    assert_success(&output);
    assert!(stdout(&output).contains(&secret), "{}", stdout(&output));
}

#[test]
fn emulator_route53_get_hosted_zone() {
    let zone_name = format!("{}.example.com.", unique_name("wws-zone"));
    let caller_ref = unique_name("wws-ref");
    let output = host_aws(&[
        "route53",
        "create-hosted-zone",
        "--name",
        &zone_name,
        "--caller-reference",
        &caller_ref,
    ]);
    assert_success(&output);
    let zone_id = json_value(&stdout(&output), "Id");
    let _zone = Resource {
        cleanup: vec![
            "route53".into(),
            "delete-hosted-zone".into(),
            "--id".into(),
            zone_id.clone(),
        ],
    };
    let described = cli(&["route53", "get-hosted-zone", "--id", &zone_id]);
    assert_success(&described);
    assert!(
        stdout(&described).contains("\"hostedZone\":"),
        "{}",
        stdout(&described)
    );
}

#[test]
fn emulator_logs_describe_log_streams() {
    let group = unique_name("wws-log-group");
    let _group = Resource::create(
        &["logs", "create-log-group", "--log-group-name", &group],
        &["logs", "delete-log-group", "--log-group-name", &group],
    );
    let output = cli(&["logs", "describe-log-streams", "--log-group-name", &group]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("\"logStreams\":"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn emulator_glacier_describe_vault() {
    let vault = unique_name("wws-vault");
    let _vault = Resource::create(
        &[
            "glacier",
            "create-vault",
            "--vault-name",
            &vault,
            "--account-id",
            "-",
        ],
        &[
            "glacier",
            "delete-vault",
            "--vault-name",
            &vault,
            "--account-id",
            "-",
        ],
    );
    let output = cli(&[
        "glacier",
        "describe-vault",
        "--vault-name",
        &vault,
        "--account-id",
        "-",
    ]);
    assert_success(&output);
    assert!(stdout(&output).contains(&vault), "{}", stdout(&output));
}

#[test]
fn emulator_events_describe_rule() {
    let rule = unique_name("wws-rule");
    let _rule = Resource::create(
        &[
            "events",
            "put-rule",
            "--name",
            &rule,
            "--event-pattern",
            "{\"source\":[\"wws.test\"]}",
        ],
        &["events", "delete-rule", "--name", &rule],
    );
    let output = cli(&["events", "describe-rule", "--name", &rule]);
    assert_success(&output);
    assert!(stdout(&output).contains(&rule), "{}", stdout(&output));
}

#[test]
fn emulator_s3api_head_object() {
    let bucket = unique_name("wws-head");
    let _bucket = Resource::create(
        &["s3api", "create-bucket", "--bucket", &bucket],
        &["s3", "rb", &format!("s3://{bucket}"), "--force"],
    );
    let key = "head-test.txt";
    let body_path = format!("/tmp/{bucket}-head-body.txt");
    std::fs::write(&body_path, "head object body\n").unwrap();
    let put = host_aws(&[
        "s3api",
        "put-object",
        "--bucket",
        &bucket,
        "--key",
        key,
        "--body",
        &body_path,
    ]);
    std::fs::remove_file(&body_path).ok();
    assert_success(&put);
    let output = cli(&["s3api", "head-object", "--bucket", &bucket, "--key", key]);
    assert_success(&output);
    assert!(stdout(&output).contains('{'), "{}", stdout(&output));
}

#[test]
fn emulator_ecr_describe_images() {
    let repo = unique_name("wws-repo");
    let _repo = Resource::create(
        &["ecr", "create-repository", "--repository-name", &repo],
        &[
            "ecr",
            "delete-repository",
            "--repository-name",
            &repo,
            "--force",
        ],
    );
    let output = cli(&["ecr", "describe-images", "--repository-name", &repo]);
    assert_success(&output);
    assert!(
        stdout(&output).contains("\"imageDetails\":"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn emulator_acm_describe_certificate() {
    let domain = format!("{}.example.com", unique_name("wws-cert"));
    let output = host_aws(&[
        "acm",
        "request-certificate",
        "--domain-name",
        &domain,
        "--validation-method",
        "DNS",
    ]);
    assert_success(&output);
    let cert_arn = json_value(&stdout(&output), "CertificateArn");
    let _cert = Resource {
        cleanup: vec![
            "acm".into(),
            "delete-certificate".into(),
            "--certificate-arn".into(),
            cert_arn.clone(),
        ],
    };
    let described = cli(&[
        "acm",
        "describe-certificate",
        "--certificate-arn",
        &cert_arn,
    ]);
    assert_success(&described);
    assert!(
        stdout(&described).contains(&domain),
        "{}",
        stdout(&described)
    );
}

#[test]
fn emulator_dsql_get_cluster() {
    let output = host_aws(&["dsql", "create-cluster"]);
    assert_success(&output);
    let identifier = json_value(&stdout(&output), "identifier");
    let _cluster = Resource {
        cleanup: vec![
            "dsql".into(),
            "delete-cluster".into(),
            "--identifier".into(),
            identifier.clone(),
        ],
    };
    let described = cli(&["dsql", "get-cluster", "--identifier", &identifier]);
    assert_success(&described);
    assert!(
        stdout(&described).contains(&identifier),
        "{}",
        stdout(&described)
    );
}

#[test]
fn emulator_ses_get_identity_verification_attributes() {
    let email = format!("{}@example.com", unique_name("wws-ses"));
    let _identity = Resource::create(
        &["ses", "verify-email-identity", "--email-address", &email],
        &["ses", "delete-identity", "--identity", &email],
    );
    let output = cli(&[
        "ses",
        "get-identity-verification-attributes",
        "--identities",
        &email,
    ]);
    assert_success(&output);
    assert!(stdout(&output).contains(&email), "{}", stdout(&output));
}

#[test]
fn emulator_apigateway_get_rest_api() {
    let api_name = unique_name("wws-api");
    let output = host_aws(&["apigateway", "create-rest-api", "--name", &api_name]);
    assert_success(&output);
    let api_id = json_value(&stdout(&output), "id");
    let _api = Resource {
        cleanup: vec![
            "apigateway".into(),
            "delete-rest-api".into(),
            "--rest-api-id".into(),
            api_id.clone(),
        ],
    };
    let described = cli(&["apigateway", "get-rest-api", "--rest-api-id", &api_id]);
    assert_success(&described);
    assert!(
        stdout(&described).contains(&api_name),
        "{}",
        stdout(&described)
    );
}

#[test]
fn emulator_appconfig_get_application() {
    let app_name = unique_name("wws-appconfig");
    let output = host_aws(&["appconfig", "create-application", "--name", &app_name]);
    assert_success(&output);
    let app_id = json_value(&stdout(&output), "Id");
    let _app = Resource {
        cleanup: vec![
            "appconfig".into(),
            "delete-application".into(),
            "--application-id".into(),
            app_id.clone(),
        ],
    };
    let described = cli(&["appconfig", "get-application", "--application-id", &app_id]);
    assert_success(&described);
    assert!(
        stdout(&described).contains(&app_name),
        "{}",
        stdout(&described)
    );
}
