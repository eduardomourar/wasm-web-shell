use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_state_machines {
    use super::*;
    use crate::stepfunctions::list_state_machines::{ListStateMachines, list_state_machines};

    #[test]
    fn args_default() {
        let args = ListStateMachines {
            max_results: None,
            next_token: None,
        };
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"stateMachines":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_sfn::Client::new(&config);
        let result = list_state_machines(
            &client,
            ListStateMachines {
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["stateMachines"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "stateMachines": [
                {
                    "stateMachineArn": "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine",
                    "name": "test-machine",
                    "type": "STANDARD",
                    "creationDate": 1690000000
                }
            ],
            "nextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_sfn::Client::new(&config);
        let result = list_state_machines(
            &client,
            ListStateMachines {
                max_results: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let state_machines = val["stateMachines"].as_array().unwrap();
        assert_eq!(state_machines.len(), 1);
        assert_eq!(
            state_machines[0]["stateMachineArn"],
            "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine"
        );
        assert_eq!(state_machines[0]["name"], "test-machine");
        assert_eq!(state_machines[0]["type"], "STANDARD");
        assert_eq!(state_machines[0]["creationDate"], 1690000000);
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod describe_state_machine {
    use super::*;
    use crate::stepfunctions::describe_state_machine::{
        DescribeStateMachine, describe_state_machine,
    };

    #[test]
    fn args_default() {
        let args = DescribeStateMachine {
            state_machine_arn: "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine"
                .to_string(),
        };
        assert_eq!(
            args.state_machine_arn,
            "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine"
        );
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "stateMachineArn": "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine",
            "name": "test-machine",
            "status": "ACTIVE",
            "type": "STANDARD",
            "roleArn": "arn:aws:iam::123456789012:role/test-role",
            "definition": "{}",
            "creationDate": 1690000000
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_0,
            ))
            .build()
            .await;
        let client = aws_sdk_sfn::Client::new(&config);
        let result = describe_state_machine(
            &client,
            DescribeStateMachine {
                state_machine_arn:
                    "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(
            val["stateMachineArn"],
            "arn:aws:states:us-east-1:123456789012:stateMachine:test-machine"
        );
        assert_eq!(val["name"], "test-machine");
        assert_eq!(val["status"], "ACTIVE");
        assert_eq!(val["type"], "STANDARD");
        assert_eq!(val["roleArn"], "arn:aws:iam::123456789012:role/test-role");
        assert_eq!(val["definition"], "{}");
        assert_eq!(val["creationDate"], 1690000000);
    }
}
