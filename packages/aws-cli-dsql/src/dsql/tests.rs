use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_clusters {
    use super::*;
    use crate::dsql::list_clusters::{ListClusters, list_clusters};

    #[test]
    fn args_default() {
        let args = ListClusters {
            max_results: None,
            next_token: None,
        };
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"clusters":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_dsql::Client::new(&config);
        let result = list_clusters(
            &client,
            ListClusters {
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["clusters"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "clusters": [
                {
                    "identifier": "abcdefghijklmnopqrstuvwxyz",
                    "arn": "arn:aws:dsql:us-east-1:123456789012:cluster/abcdefghijklmnopqrstuvwxyz"
                }
            ],
            "nextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_dsql::Client::new(&config);
        let result = list_clusters(
            &client,
            ListClusters {
                max_results: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let clusters = val["clusters"].as_array().unwrap();
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0]["identifier"], "abcdefghijklmnopqrstuvwxyz");
        assert_eq!(
            clusters[0]["arn"],
            "arn:aws:dsql:us-east-1:123456789012:cluster/abcdefghijklmnopqrstuvwxyz"
        );
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod get_cluster {
    use super::*;
    use crate::dsql::get_cluster::{GetCluster, get_cluster};

    #[test]
    fn args_default() {
        let args = GetCluster {
            identifier: "abcdefghijklmnopqrstuvwxyz".to_string(),
        };
        assert_eq!(args.identifier, "abcdefghijklmnopqrstuvwxyz");
    }

    #[async_test]
    async fn get_success() {
        let json_resp = r#"{
            "identifier": "abcdefghijklmnopqrstuvwxyz",
            "arn": "arn:aws:dsql:us-east-1:123456789012:cluster/abcdefghijklmnopqrstuvwxyz",
            "status": "ACTIVE",
            "creationTime": 1690000000,
            "deletionProtectionEnabled": true,
            "encryptionDetails": {
                "encryptionType": "AWS_OWNED_KMS_KEY",
                "encryptionStatus": "ENABLED"
            }
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::RestJson1,
            ))
            .build()
            .await;
        let client = aws_sdk_dsql::Client::new(&config);
        let result = get_cluster(
            &client,
            GetCluster {
                identifier: "abcdefghijklmnopqrstuvwxyz".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["identifier"], "abcdefghijklmnopqrstuvwxyz");
        assert_eq!(
            val["arn"],
            "arn:aws:dsql:us-east-1:123456789012:cluster/abcdefghijklmnopqrstuvwxyz"
        );
        assert_eq!(val["status"], "ACTIVE");
        assert_eq!(val["creationTime"], 1690000000);
        assert_eq!(val["deletionProtectionEnabled"], true);
        assert_eq!(
            val["encryptionDetails"]["encryptionType"],
            "AWS_OWNED_KMS_KEY"
        );
        assert_eq!(val["encryptionDetails"]["encryptionStatus"], "ENABLED");
    }
}
