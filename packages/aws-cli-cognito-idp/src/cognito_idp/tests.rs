use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_user_pools {
    use super::*;
    use crate::cognito_idp::list_user_pools::{ListUserPools, list_user_pools};

    #[test]
    fn args_default() {
        let args = ListUserPools {
            max_results: 20,
            next_token: None,
        };
        assert_eq!(args.max_results, 20);
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"UserPools":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_cognitoidentityprovider::Client::new(&config);
        let result = list_user_pools(
            &client,
            ListUserPools {
                max_results: 1,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["userPools"].as_array().unwrap().len(), 0);
    }
}

mod describe_user_pool {
    use super::*;
    use crate::cognito_idp::describe_user_pool::{DescribeUserPool, describe_user_pool};

    #[test]
    fn args_default() {
        let args = DescribeUserPool {
            user_pool_id: "us-east-1_test".to_string(),
        };
        assert_eq!(args.user_pool_id, "us-east-1_test");
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"UserPool":{"Id":"us-east-1_test","Name":"my-pool"}}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_cognitoidentityprovider::Client::new(&config);
        let result = describe_user_pool(
            &client,
            DescribeUserPool {
                user_pool_id: "us-east-1_test".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert!(val["userPool"].as_str().unwrap().contains("my-pool"));
    }
}
