use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_models {
    use super::*;
    use crate::sagemaker::list_models::{ListModels, list_models};

    #[test]
    fn args_default() {
        let args = ListModels {
            name_contains: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.name_contains.is_none());
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "Models": [
                {
                    "ModelName": "my-model",
                    "ModelArn": "arn:aws:sagemaker:us-east-1:123456789012:model/my-model",
                    "CreationTime": 1690000000
                }
            ],
            "NextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_sagemaker::Client::new(&config);
        let result = list_models(
            &client,
            ListModels {
                name_contains: None,
                max_results: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let models = val["models"].as_array().unwrap();
        assert_eq!(models.len(), 1);
        assert_eq!(models[0]["modelName"], "my-model");
        assert_eq!(
            models[0]["modelArn"],
            "arn:aws:sagemaker:us-east-1:123456789012:model/my-model"
        );
        assert_eq!(models[0]["creationTime"], 1690000000);
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod describe_model {
    use super::*;
    use crate::sagemaker::describe_model::{DescribeModel, describe_model};

    #[test]
    fn args_default() {
        let args = DescribeModel {
            model_name: "my-model".to_string(),
        };
        assert_eq!(args.model_name, "my-model");
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "ModelName": "my-model",
            "ModelArn": "arn:aws:sagemaker:us-east-1:123456789012:model/my-model",
            "CreationTime": 1690000000,
            "ExecutionRoleArn": "arn:aws:iam::123456789012:role/sagemaker-role",
            "EnableNetworkIsolation": true
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_sagemaker::Client::new(&config);
        let result = describe_model(
            &client,
            DescribeModel {
                model_name: "my-model".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["modelName"], "my-model");
        assert_eq!(
            val["modelArn"],
            "arn:aws:sagemaker:us-east-1:123456789012:model/my-model"
        );
        assert_eq!(val["creationTime"], 1690000000);
        assert_eq!(
            val["executionRoleArn"],
            "arn:aws:iam::123456789012:role/sagemaker-role"
        );
        assert_eq!(val["enableNetworkIsolation"], true);
    }
}

mod list_endpoints {
    use super::*;
    use crate::sagemaker::list_endpoints::{ListEndpoints, list_endpoints};

    #[test]
    fn args_default() {
        let args = ListEndpoints {
            name_contains: None,
            status_equals: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.name_contains.is_none());
        assert!(args.status_equals.is_none());
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "Endpoints": [
                {
                    "EndpointName": "my-endpoint",
                    "EndpointArn": "arn:aws:sagemaker:us-east-1:123456789012:endpoint/my-endpoint",
                    "CreationTime": 1690000000,
                    "LastModifiedTime": 1690000500,
                    "EndpointStatus": "InService"
                }
            ],
            "NextToken": null
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_sagemaker::Client::new(&config);
        let result = list_endpoints(
            &client,
            ListEndpoints {
                name_contains: None,
                status_equals: Some("InService".to_string()),
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let endpoints = val["endpoints"].as_array().unwrap();
        assert_eq!(endpoints.len(), 1);
        assert_eq!(endpoints[0]["endpointName"], "my-endpoint");
        assert_eq!(
            endpoints[0]["endpointArn"],
            "arn:aws:sagemaker:us-east-1:123456789012:endpoint/my-endpoint"
        );
        assert_eq!(endpoints[0]["creationTime"], 1690000000);
        assert_eq!(endpoints[0]["lastModifiedTime"], 1690000500);
        assert_eq!(endpoints[0]["endpointStatus"], "InService");
    }
}

mod describe_endpoint {
    use super::*;
    use crate::sagemaker::describe_endpoint::{DescribeEndpoint, describe_endpoint};

    #[test]
    fn args_default() {
        let args = DescribeEndpoint {
            endpoint_name: "my-endpoint".to_string(),
        };
        assert_eq!(args.endpoint_name, "my-endpoint");
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "EndpointName": "my-endpoint",
            "EndpointArn": "arn:aws:sagemaker:us-east-1:123456789012:endpoint/my-endpoint",
            "EndpointConfigName": "my-endpoint-config",
            "EndpointStatus": "InService",
            "CreationTime": 1690000000,
            "LastModifiedTime": 1690000500
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_sagemaker::Client::new(&config);
        let result = describe_endpoint(
            &client,
            DescribeEndpoint {
                endpoint_name: "my-endpoint".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["endpointName"], "my-endpoint");
        assert_eq!(
            val["endpointArn"],
            "arn:aws:sagemaker:us-east-1:123456789012:endpoint/my-endpoint"
        );
        assert_eq!(val["endpointConfigName"], "my-endpoint-config");
        assert_eq!(val["endpointStatus"], "InService");
        assert_eq!(val["creationTime"], 1690000000);
        assert_eq!(val["lastModifiedTime"], 1690000500);
    }
}
