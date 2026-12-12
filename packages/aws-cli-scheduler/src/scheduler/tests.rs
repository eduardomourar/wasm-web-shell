use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_schedules {
    use super::*;
    use crate::scheduler::list_schedules::{ListSchedules, list_schedules};

    #[test]
    fn args_default() {
        let args = ListSchedules {
            group_name: None,
            state: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.group_name.is_none());
        assert!(args.state.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"Schedules":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_scheduler::Client::new(&config);
        let result = list_schedules(
            &client,
            ListSchedules {
                group_name: None,
                state: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["schedules"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "Schedules": [
                {
                    "Name": "my-schedule",
                    "Arn": "arn:aws:scheduler:us-east-1:123456789012:schedule/default/my-schedule",
                    "GroupName": "default",
                    "State": "ENABLED",
                    "CreationDate": 1690000000,
                    "LastModificationDate": 1690000001
                }
            ],
            "NextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_scheduler::Client::new(&config);
        let result = list_schedules(
            &client,
            ListSchedules {
                group_name: Some("default".to_string()),
                state: None,
                max_results: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let schedules = val["schedules"].as_array().unwrap();
        assert_eq!(schedules.len(), 1);
        assert_eq!(schedules[0]["name"], "my-schedule");
        assert_eq!(
            schedules[0]["arn"],
            "arn:aws:scheduler:us-east-1:123456789012:schedule/default/my-schedule"
        );
        assert_eq!(schedules[0]["groupName"], "default");
        assert_eq!(schedules[0]["state"], "ENABLED");
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod get_schedule {
    use super::*;
    use crate::scheduler::get_schedule::{GetSchedule, get_schedule};

    #[test]
    fn args_default() {
        let args = GetSchedule {
            name: "my-schedule".to_string(),
            group_name: None,
        };
        assert_eq!(args.name, "my-schedule");
    }

    #[async_test]
    async fn get_success() {
        let json_resp = r#"{
            "Name": "my-schedule",
            "Arn": "arn:aws:scheduler:us-east-1:123456789012:schedule/default/my-schedule",
            "GroupName": "default",
            "State": "ENABLED",
            "ScheduleExpression": "rate(5 minutes)",
            "Description": "test schedule",
            "CreationDate": 1690000000,
            "LastModificationDate": 1690000001,
            "FlexibleTimeWindow": {"Mode": "OFF"},
            "Target": {"Arn": "arn:aws:lambda:us-east-1:123456789012:function:my-function", "RoleArn": "arn:aws:iam::123456789012:role/my-role"}
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_scheduler::Client::new(&config);
        let result = get_schedule(
            &client,
            GetSchedule {
                name: "my-schedule".to_string(),
                group_name: Some("default".to_string()),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["name"], "my-schedule");
        assert_eq!(
            val["arn"],
            "arn:aws:scheduler:us-east-1:123456789012:schedule/default/my-schedule"
        );
        assert_eq!(val["groupName"], "default");
        assert_eq!(val["state"], "ENABLED");
        assert_eq!(val["scheduleExpression"], "rate(5 minutes)");
        assert_eq!(val["description"], "test schedule");
        assert_eq!(val["creationDate"], 1690000000);
        assert_eq!(val["lastModificationDate"], 1690000001);
    }
}
