use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod describe_trails {
    use super::*;
    use crate::cloudtrail::describe_trails::{DescribeTrails, describe_trails};

    #[test]
    fn args_default() {
        let args = DescribeTrails {
            include_shadow_trails: None,
            trail_name_list: None,
        };
        assert!(args.include_shadow_trails.is_none());
        assert!(args.trail_name_list.is_none());
    }

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{"trailList":[{"Name":"my-trail","TrailARN":"arn:aws:cloudtrail:us-east-1:123456789012:trail/my-trail","S3BucketName":"my-bucket","IsMultiRegionTrail":true}]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudtrail::Client::new(&config);
        let result = describe_trails(
            &client,
            DescribeTrails {
                include_shadow_trails: None,
                trail_name_list: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let trails = val["trailList"].as_array().unwrap();
        assert_eq!(trails.len(), 1);
        assert_eq!(trails[0]["name"], "my-trail");
        assert_eq!(trails[0]["isMultiRegionTrail"], true);
    }
}

mod lookup_events {
    use super::*;
    use crate::cloudtrail::lookup_events::{LookupEvents, lookup_events};

    #[test]
    fn args_default() {
        let args = LookupEvents {
            event_category: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.event_category.is_none());
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"Events":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudtrail::Client::new(&config);
        let result = lookup_events(
            &client,
            LookupEvents {
                event_category: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["events"].as_array().unwrap().len(), 0);
    }
}
