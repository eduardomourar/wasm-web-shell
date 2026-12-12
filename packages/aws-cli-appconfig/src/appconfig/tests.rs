use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_applications {
    use super::*;
    use crate::appconfig::list_applications::{ListApplications, list_applications};

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{
            "Items": [
                {
                    "Id": "abc1234",
                    "Name": "my-app",
                    "Description": "My test application"
                }
            ]
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_appconfig::Client::new(&config);

        let result = list_applications(&client, ListApplications {})
            .await
            .unwrap();

        let items = result["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["id"], "abc1234");
        assert_eq!(items[0]["name"], "my-app");
        assert_eq!(items[0]["description"], "My test application");
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"Items":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_appconfig::Client::new(&config);

        let result = list_applications(&client, ListApplications {})
            .await
            .unwrap();

        assert_eq!(result["items"].as_array().unwrap().len(), 0);
    }
}

mod get_application {
    use super::*;
    use crate::appconfig::get_application::{GetApplication, get_application};

    #[test]
    fn args_default() {
        let args = GetApplication {
            application_id: "abc1234".to_string(),
        };
        assert_eq!(args.application_id, "abc1234");
    }

    #[async_test]
    async fn get_success() {
        let json_resp = r#"{
            "Id": "abc1234",
            "Name": "my-app",
            "Description": "My test application"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_appconfig::Client::new(&config);

        let result = get_application(
            &client,
            GetApplication {
                application_id: "abc1234".to_string(),
            },
        )
        .await
        .unwrap();

        assert_eq!(result["id"], "abc1234");
        assert_eq!(result["name"], "my-app");
        assert_eq!(result["description"], "My test application");
    }
}
