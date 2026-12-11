use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod describe_repositories {
    use super::*;
    use crate::ecr::describe_repositories::{DescribeRepositories, describe_repositories};

    #[test]
    fn args_default() {
        let args = DescribeRepositories {
            repository_names: None,
            registry_id: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.repository_names.is_none());
        assert!(args.registry_id.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "repositories": [
                {
                    "repositoryArn": "arn:aws:ecr:us-east-2:123456789012:repository/my-repo",
                    "registryId": "123456789012",
                    "repositoryName": "my-repo",
                    "repositoryUri": "123456789012.dkr.ecr.us-east-2.amazonaws.com/my-repo",
                    "createdAt": 1690000000,
                    "imageTagMutability": "MUTABLE",
                    "imageScanningConfiguration": {
                        "scanOnPush": true
                    },
                    "encryptionConfiguration": {
                        "encryptionType": "AES256"
                    }
                }
            ],
            "nextToken": null
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecr::Client::new(&config);
        let result = describe_repositories(
            &client,
            DescribeRepositories {
                repository_names: Some(vec!["my-repo".to_string()]),
                registry_id: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let repos = val["repositories"].as_array().unwrap();
        assert_eq!(repos.len(), 1);
        assert_eq!(repos[0]["repositoryName"], "my-repo");
        assert_eq!(repos[0]["registryId"], "123456789012");
        assert_eq!(repos[0]["imageTagMutability"], "MUTABLE");
        assert_eq!(repos[0]["imageScanningConfiguration"]["scanOnPush"], true);
        assert_eq!(
            repos[0]["encryptionConfiguration"]["encryptionType"],
            "AES256"
        );
    }
}

mod describe_images {
    use super::*;
    use crate::ecr::describe_images::{DescribeImages, describe_images};

    #[test]
    fn args_default() {
        let args = DescribeImages {
            repository_name: "my-repo".to_string(),
            registry_id: None,
            max_results: None,
            next_token: None,
        };
        assert_eq!(args.repository_name, "my-repo");
        assert!(args.registry_id.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "imageDetails": [
                {
                    "registryId": "123456789012",
                    "repositoryName": "my-repo",
                    "imageDigest": "sha256:abcd1234",
                    "imageTags": ["latest", "v1"],
                    "imageSizeInBytes": 123456,
                    "imagePushedAt": 1690000000,
                    "imageScanStatus": {
                        "status": "COMPLETE",
                        "description": "The scan was completed successfully."
                    },
                    "lastRecordedPullTime": 1690000500
                }
            ],
            "nextToken": null
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecr::Client::new(&config);
        let result = describe_images(
            &client,
            DescribeImages {
                repository_name: "my-repo".to_string(),
                registry_id: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let images = val["imageDetails"].as_array().unwrap();
        assert_eq!(images.len(), 1);
        assert_eq!(images[0]["repositoryName"], "my-repo");
        assert_eq!(images[0]["imageDigest"], "sha256:abcd1234");
        assert_eq!(images[0]["imageTags"], serde_json::json!(["latest", "v1"]));
        assert_eq!(images[0]["imageSizeInBytes"], 123456);
        assert_eq!(images[0]["imageScanStatus"]["status"], "COMPLETE");
    }
}
