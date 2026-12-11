use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_keys {
    use super::*;
    use crate::payment_cryptography::list_keys::{ListKeysArgs, list_keys};

    #[test]
    fn args_default() {
        let args = ListKeysArgs {
            key_state: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.key_state.is_none());
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"Keys":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_paymentcryptography::Client::new(&config);
        let result = list_keys(
            &client,
            ListKeysArgs {
                key_state: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["keys"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "Keys": [
                {
                    "KeyArn": "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop",
                    "KeyState": "CREATE_COMPLETE",
                    "KeyCheckValue": "A1B2C3",
                    "Exportable": true,
                    "Enabled": true
                }
            ],
            "NextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_paymentcryptography::Client::new(&config);
        let result = list_keys(
            &client,
            ListKeysArgs {
                key_state: Some("CREATE_COMPLETE".to_string()),
                max_results: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let keys = val["keys"].as_array().unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(
            keys[0]["keyArn"],
            "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop"
        );
        assert_eq!(keys[0]["keyState"], "CREATE_COMPLETE");
        assert_eq!(keys[0]["keyCheckValue"], "A1B2C3");
        assert_eq!(keys[0]["exportable"], true);
        assert_eq!(keys[0]["enabled"], true);
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod get_key {
    use super::*;
    use crate::payment_cryptography::get_key::{GetKeyArgs, get_key};

    #[test]
    fn args_default() {
        let args = GetKeyArgs {
            key_identifier:
                "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop"
                    .to_string(),
        };
        assert_eq!(
            args.key_identifier,
            "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop"
        );
    }

    #[async_test]
    async fn get_success() {
        let json_resp = r#"{
            "Key": {
                "KeyArn": "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop",
                "KeyCheckValue": "A1B2C3",
                "KeyCheckValueAlgorithm": "CMAC",
                "Enabled": true,
                "Exportable": true,
                "KeyState": "CREATE_COMPLETE",
                "KeyOrigin": "AWS_PAYMENT_CRYPTOGRAPHY",
                "CreateTimestamp": 1690000000,
                "UsageStartTimestamp": 1690000100
            }
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_paymentcryptography::Client::new(&config);
        let result = get_key(
            &client,
            GetKeyArgs {
                key_identifier:
                    "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop"
                        .to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(
            val["key"]["keyArn"],
            "arn:aws:payment-cryptography:us-east-1:123456789012:key/abcdefghijklmnop"
        );
        assert_eq!(val["key"]["keyState"], "CREATE_COMPLETE");
        assert_eq!(val["key"]["keyCheckValue"], "A1B2C3");
        assert_eq!(val["key"]["exportable"], true);
        assert_eq!(val["key"]["enabled"], true);
        assert_eq!(val["key"]["createTimestamp"], 1690000000);
        assert_eq!(val["key"]["usageStartTimestamp"], 1690000100);
        assert!(val["key"]["usageStopTimestamp"].is_null());
    }
}
