use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod describe_scalable_targets {
    use super::*;
    use crate::application_autoscaling::describe_scalable_targets::{
        DescribeScalableTargets, describe_scalable_targets,
    };

    #[test]
    fn args_default() {
        let args = DescribeScalableTargets {
            service_namespace: "ecs".to_string(),
            resource_ids: None,
            scalable_dimension: None,
        };
        assert_eq!(args.service_namespace, "ecs");
        assert!(args.resource_ids.is_none());
        assert!(args.scalable_dimension.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "ScalableTargets": [
                {
                    "ServiceNamespace": "ecs",
                    "ResourceId": "service/default/web-app",
                    "ScalableDimension": "ecs:service:DesiredCount",
                    "MinCapacity": 1,
                    "MaxCapacity": 10,
                    "RoleARN": "arn:aws:iam::123456789012:role/aws-service-role",
                    "CreationTime": 1690000000
                }
            ]
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_applicationautoscaling::Client::new(&config);
        let result = describe_scalable_targets(
            &client,
            DescribeScalableTargets {
                service_namespace: "ecs".to_string(),
                resource_ids: Some(vec!["service/default/web-app".to_string()]),
                scalable_dimension: Some("ecs:service:DesiredCount".to_string()),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let targets = val["scalableTargets"].as_array().unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0]["serviceNamespace"], "ecs");
        assert_eq!(targets[0]["resourceId"], "service/default/web-app");
        assert_eq!(targets[0]["minCapacity"], 1);
        assert_eq!(targets[0]["maxCapacity"], 10);
    }
}

mod describe_scaling_policies {
    use super::*;
    use crate::application_autoscaling::describe_scaling_policies::{
        DescribeScalingPolicies, describe_scaling_policies,
    };

    #[test]
    fn args_default() {
        let args = DescribeScalingPolicies {
            service_namespace: "dynamodb".to_string(),
            resource_id: None,
            scalable_dimension: None,
            policy_names: None,
        };
        assert_eq!(args.service_namespace, "dynamodb");
        assert!(args.resource_id.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "ScalingPolicies": [
                {
                    "PolicyARN": "arn:aws:application-autoscaling:us-east-2:123456789012:scalingPolicy:test",
                    "PolicyName": "web-app-scaling-policy",
                    "ServiceNamespace": "dynamodb",
                    "ResourceId": "table/my-table",
                    "ScalableDimension": "dynamodb:table:ReadCapacityUnits",
                    "PolicyType": "TargetTrackingScaling",
                    "CreationTime": 1690000000
                }
            ]
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_applicationautoscaling::Client::new(&config);
        let result = describe_scaling_policies(
            &client,
            DescribeScalingPolicies {
                service_namespace: "dynamodb".to_string(),
                resource_id: Some("table/my-table".to_string()),
                scalable_dimension: Some("dynamodb:table:ReadCapacityUnits".to_string()),
                policy_names: Some(vec!["web-app-scaling-policy".to_string()]),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let policies = val["scalingPolicies"].as_array().unwrap();
        assert_eq!(policies.len(), 1);
        assert_eq!(policies[0]["policyName"], "web-app-scaling-policy");
        assert_eq!(policies[0]["serviceNamespace"], "dynamodb");
        assert_eq!(policies[0]["policyType"], "TargetTrackingScaling");
    }
}
