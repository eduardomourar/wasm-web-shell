use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod get_rest_apis {
    use super::*;
    use crate::apigateway::get_rest_apis::{GetRestApis, get_rest_apis};

    #[test]
    fn args_default() {
        let args = GetRestApis {
            limit: None,
            position: None,
        };
        assert!(args.limit.is_none());
        assert!(args.position.is_none());
    }

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{
            "item": [
                {
                    "id": "abc123def4",
                    "name": "my-api",
                    "description": "Test REST API",
                    "createdDate": 1700000000,
                    "version": "1.0",
                    "apiKeySource": "HEADER",
                    "endpointConfiguration": {
                        "types": ["EDGE"]
                    },
                    "disableExecuteApiEndpoint": false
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
        let client = aws_sdk_apigateway::Client::new(&config);
        let result = get_rest_apis(
            &client,
            GetRestApis {
                limit: None,
                position: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let items = val["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["id"], "abc123def4");
        assert_eq!(items[0]["name"], "my-api");
        assert_eq!(items[0]["apiKeySource"], "HEADER");
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"item": []}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_apigateway::Client::new(&config);
        let result = get_rest_apis(
            &client,
            GetRestApis {
                limit: None,
                position: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["items"].as_array().unwrap().len(), 0);
    }
}

mod get_rest_api {
    use super::*;
    use crate::apigateway::get_rest_api::{GetRestApi, get_rest_api};

    #[test]
    fn args_default() {
        let args = GetRestApi {
            rest_api_id: "abc123def4".to_string(),
        };
        assert_eq!(args.rest_api_id, "abc123def4");
    }

    #[async_test]
    async fn read_success() {
        let json_resp = r#"{
            "id": "abc123def4",
            "name": "my-api",
            "description": "Test REST API",
            "createdDate": 1700000000,
            "version": "1.0",
            "apiKeySource": "HEADER",
            "endpointConfiguration": {
                "types": ["REGIONAL"]
            },
            "disableExecuteApiEndpoint": true
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_apigateway::Client::new(&config);
        let result = get_rest_api(
            &client,
            GetRestApi {
                rest_api_id: "abc123def4".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["id"], "abc123def4");
        assert_eq!(val["name"], "my-api");
        assert_eq!(val["disableExecuteApiEndpoint"], true);
        assert_eq!(val["endpointConfiguration"]["types"][0], "REGIONAL");
    }
}
