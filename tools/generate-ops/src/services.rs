/// Map CSV service name → Rust SDK crate identifier.
pub fn sdk_crate(service: &str) -> Option<String> {
    Some(match service {
        "application-autoscaling" => "aws_sdk_applicationautoscaling".to_string(),
        "cognito-idp" => "aws_sdk_cognitoidentityprovider".to_string(),
        "configservice" => "aws_sdk_config".to_string(),
        "elb" => "aws_sdk_elasticloadbalancing".to_string(),
        "elbv2" => "aws_sdk_elasticloadbalancingv2".to_string(),
        "events" => "aws_sdk_eventbridge".to_string(),
        "logs" => "aws_sdk_cloudwatchlogs".to_string(),
        "payment-cryptography" => "aws_sdk_paymentcryptography".to_string(),
        "s3api" => "aws_sdk_s3".to_string(),
        "stepfunctions" => "aws_sdk_sfn".to_string(),
        _ => format!("aws_sdk_{}", service),
    })
}

/// Map CSV service name → Smithy model filename (without .json).
pub fn smithy_model_name(service: &str) -> String {
    match service {
        "apigateway" => "api-gateway".into(),
        "application-autoscaling" => "application-auto-scaling".into(),
        "cognito-idp" => "cognito-identity-provider".into(),
        "configservice" => "config-service".into(),
        "elb" => "elastic-load-balancing".into(),
        "elbv2" => "elastic-load-balancing-v2".into(),
        "events" => "eventbridge".into(),
        "logs" => "cloudwatch-logs".into(),
        "route53" => "route-53".into(),
        "s3api" => "s3".into(),
        "secretsmanager" => "secrets-manager".into(),
        "stepfunctions" => "sfn".into(),
        _ => service.into(),
    }
}

pub fn service_dir(service: &str) -> String {
    match service {
        "cognito-idp" => "cognito_idp".into(),
        other => other.replace('-', "_"),
    }
}

/// Map CSV service name → `packages/aws-cli-<crate>` directory name.
///
/// Each AWS service is its own crate (`packages/aws-cli-<service>/`); `s3api`
/// is the one exception, sharing the `aws-cli-s3` crate with `s3` (one SDK
/// client, two top-level CLI commands — see `aws-cli-s3/src/commands.rs`).
pub fn crate_dir(service: &str) -> String {
    match service {
        "s3api" => "s3".into(),
        other => other.into(),
    }
}

/// Map CSV service name → the string literal passed as `$service_id` to
/// `run_json_command!` in `commands.rs` (used for config/endpoint
/// resolution). Defaults to the CSV service name itself.
pub fn service_id(service: &str) -> String {
    match service {
        "configservice" => "config".into(),
        "efs" => "elasticfilesystem".into(),
        "elbv2" => "elasticloadbalancing".into(),
        other => other.into(),
    }
}

pub fn is_skip_service(service: &str) -> bool {
    service == "s3"
}
