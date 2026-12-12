use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_keys {
    use super::*;
    use crate::kms::list_keys::{ListKeys, list_keys};

    #[test]
    fn args_default() {
        let args = ListKeys {
            limit: None,
            marker: None,
        };
        assert!(args.limit.is_none());
        assert!(args.marker.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"Keys":[],"Truncated":false}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_kms::Client::new(&config);
        let result = list_keys(
            &client,
            ListKeys {
                limit: None,
                marker: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["keys"].as_array().unwrap().len(), 0);
    }
}

mod describe_key {
    use super::*;
    use crate::kms::describe_key::{DescribeKey, describe_key};

    #[test]
    fn args_default() {
        let args = DescribeKey {
            key_id: "my-key-id".to_string(),
            grant_tokens: None,
        };
        assert_eq!(args.key_id, "my-key-id");
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"KeyMetadata":{"KeyId":"my-key-id","Enabled":true}}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_kms::Client::new(&config);
        let result = describe_key(
            &client,
            DescribeKey {
                key_id: "my-key-id".to_string(),
                grant_tokens: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert!(val["keyMetadata"].as_str().unwrap().contains("my-key-id"));
    }
}
