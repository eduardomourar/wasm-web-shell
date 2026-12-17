use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_streams {
    use super::*;
    use crate::kinesis::list_streams::{ListStreams, list_streams};

    #[test]
    fn args_default() {
        let args = ListStreams {
            exclusive_start_stream_name: None,
            limit: None,
            next_token: None,
        };
        assert!(args.exclusive_start_stream_name.is_none());
        assert!(args.limit.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{
            "StreamNames": ["my-stream"],
            "HasMoreStreams": false,
            "StreamSummaries": [
                {
                    "StreamName": "my-stream",
                    "StreamARN": "arn:aws:kinesis:us-east-2:123456789012:stream/my-stream",
                    "StreamStatus": "ACTIVE",
                    "StreamCreationTimestamp": 1690000000
                }
            ]
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_kinesis::Client::new(&config);
        let result = list_streams(
            &client,
            ListStreams {
                exclusive_start_stream_name: None,
                limit: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let stream_names = val["streamNames"].as_array().unwrap();
        assert_eq!(stream_names.len(), 1);
        assert_eq!(stream_names[0], "my-stream");
        assert_eq!(val["hasMoreStreams"], false);
        let summaries = val["streamSummaries"].as_array().unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0]["streamName"], "my-stream");
        assert_eq!(summaries[0]["streamStatus"], "ACTIVE");
    }
}

mod describe_stream_summary {
    use super::*;
    use crate::kinesis::describe_stream_summary::{DescribeStreamSummary, describe_stream_summary};

    #[test]
    fn args_default() {
        let args = DescribeStreamSummary {
            stream_name: Some("my-stream".to_string()),
            stream_arn: None,
        };
        assert_eq!(args.stream_name, Some("my-stream".to_string()));
        assert!(args.stream_arn.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "StreamDescriptionSummary": {
                "StreamName": "my-stream",
                "StreamARN": "arn:aws:kinesis:us-east-2:123456789012:stream/my-stream",
                "StreamStatus": "ACTIVE",
                "RetentionPeriodHours": 24,
                "StreamCreationTimestamp": 1690000000,
                "EnhancedMonitoring": [],
                "OpenShardCount": 4,
                "ConsumerCount": 2,
                "EncryptionType": "NONE"
            }
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_kinesis::Client::new(&config);
        let result = describe_stream_summary(
            &client,
            DescribeStreamSummary {
                stream_name: Some("my-stream".to_string()),
                stream_arn: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let summary = &val["streamDescriptionSummary"];
        assert_eq!(summary["streamName"], "my-stream");
        assert_eq!(summary["streamStatus"], "ACTIVE");
        assert_eq!(summary["retentionPeriodHours"], 24);
        assert_eq!(summary["openShardCount"], 4);
        assert_eq!(summary["consumerCount"], 2);
        assert_eq!(summary["encryptionType"], "NONE");
    }
}
