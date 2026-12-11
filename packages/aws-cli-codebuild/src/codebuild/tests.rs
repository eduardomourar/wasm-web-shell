use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_projects {
    use super::*;
    use crate::codebuild::list_projects::{ListProjects, list_projects};

    #[test]
    fn args_default() {
        let args = ListProjects {
            sort_by: None,
            sort_order: None,
            next_token: None,
        };
        assert!(args.sort_by.is_none());
        assert!(args.sort_order.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{"projects":["project-one","project-two"],"nextToken":"abc123"}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RpcV2Cbor,
            ))
            .build()
            .await;
        let client = aws_sdk_codebuild::Client::new(&config);

        let result = list_projects(
            &client,
            ListProjects {
                sort_by: Some("NAME".to_string()),
                sort_order: Some("ASCENDING".to_string()),
                next_token: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(
            result["projects"],
            serde_json::json!(["project-one", "project-two"])
        );
        assert_eq!(result["nextToken"], "abc123");
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"projects":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RpcV2Cbor,
            ))
            .build()
            .await;
        let client = aws_sdk_codebuild::Client::new(&config);

        let result = list_projects(
            &client,
            ListProjects {
                sort_by: None,
                sort_order: None,
                next_token: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(result["projects"].as_array().unwrap().len(), 0);
    }
}

mod batch_get_projects {
    use super::*;
    use crate::codebuild::batch_get_projects::{BatchGetProjects, batch_get_projects};

    #[test]
    fn args_default() {
        let args = BatchGetProjects {
            names: vec!["my-project".to_string()],
        };
        assert_eq!(args.names, vec!["my-project".to_string()]);
    }

    #[async_test]
    async fn get_success() {
        let json_resp = r#"{
            "projects": [
                {
                    "name": "my-project",
                    "arn": "arn:aws:codebuild:us-east-2:123456789012:project/my-project",
                    "description": "test project",
                    "source": {
                        "type": "GITHUB",
                        "location": "https://github.com/example/repo.git"
                    },
                    "artifacts": {
                        "type": "NO_ARTIFACTS"
                    },
                    "environment": {
                        "type": "LINUX_CONTAINER",
                        "image": "aws/codebuild/standard:7.0",
                        "computeType": "BUILD_GENERAL1_SMALL"
                    },
                    "serviceRole": "arn:aws:iam::123456789012:role/service-role/codebuild"
                }
            ],
            "projectsNotFound": ["missing-project"]
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RpcV2Cbor,
            ))
            .build()
            .await;
        let client = aws_sdk_codebuild::Client::new(&config);

        let result = batch_get_projects(
            &client,
            BatchGetProjects {
                names: vec!["my-project".to_string(), "missing-project".to_string()],
            },
        )
        .await
        .unwrap();

        let projects = result["projects"].as_array().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0]["name"], "my-project");
        assert_eq!(
            projects[0]["arn"],
            "arn:aws:codebuild:us-east-2:123456789012:project/my-project"
        );
        assert_eq!(projects[0]["source"]["type"], "GITHUB");
        assert_eq!(
            projects[0]["source"]["location"],
            "https://github.com/example/repo.git"
        );
        assert_eq!(projects[0]["artifacts"]["type"], "NO_ARTIFACTS");
        assert_eq!(projects[0]["environment"]["type"], "LINUX_CONTAINER");
        assert_eq!(
            projects[0]["environment"]["image"],
            "aws/codebuild/standard:7.0"
        );
        assert_eq!(
            projects[0]["environment"]["computeType"],
            "BUILD_GENERAL1_SMALL"
        );
        assert_eq!(
            result["projectsNotFound"],
            serde_json::json!(["missing-project"])
        );
    }
}
