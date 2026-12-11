use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod describe_config_rules {
    use super::*;
    use crate::configservice::describe_config_rules::{DescribeConfigRules, describe_config_rules};

    #[test]
    fn args_default() {
        let args = DescribeConfigRules {
            config_rule_names: None,
            next_token: None,
        };
        assert!(args.config_rule_names.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"ConfigRules":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_config::Client::new(&config);
        let result = describe_config_rules(
            &client,
            DescribeConfigRules {
                config_rule_names: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["configRules"].as_array().unwrap().len(), 0);
    }
}

mod describe_configuration_recorders {
    use super::*;
    use crate::configservice::describe_configuration_recorders::{
        DescribeConfigurationRecorders, describe_configuration_recorders,
    };

    #[test]
    fn args_default() {
        let args = DescribeConfigurationRecorders {
            arn: None,
            configuration_recorder_names: None,
            service_principal: None,
        };
        assert!(args.arn.is_none());
        assert!(args.configuration_recorder_names.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"ConfigurationRecorders":[{"name":"default","roleARN":"arn:aws:iam::123456789012:role/config-role"}]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_config::Client::new(&config);
        let result = describe_configuration_recorders(
            &client,
            DescribeConfigurationRecorders {
                arn: None,
                configuration_recorder_names: None,
                service_principal: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let recorders = val["configurationRecorders"].as_array().unwrap();
        assert_eq!(recorders.len(), 1);
        assert_eq!(recorders[0]["name"], "default");
    }
}
