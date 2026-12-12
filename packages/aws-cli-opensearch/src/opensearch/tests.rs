use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_domain_names {
    use super::*;
    use crate::opensearch::list_domain_names::{ListDomainNames, list_domain_names};

    #[test]
    fn args_default() {
        let args = ListDomainNames { engine_type: None };
        assert!(args.engine_type.is_none());
    }

    #[async_test]
    async fn list_success() {
        let json_resp = r#"{
            "DomainNames": [
                {
                    "DomainName": "my-domain",
                    "EngineType": "OpenSearch"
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
        let client = aws_sdk_opensearch::Client::new(&config);
        let result = list_domain_names(&client, ListDomainNames { engine_type: None }).await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let domains = val["domainNames"].as_array().unwrap();
        assert_eq!(domains.len(), 1);
        assert_eq!(domains[0]["domainName"], "my-domain");
        assert_eq!(domains[0]["engineType"], "OpenSearch");
    }
}

mod describe_domain {
    use super::*;
    use crate::opensearch::describe_domain::{DescribeDomain, describe_domain};

    #[test]
    fn args_default() {
        let args = DescribeDomain {
            domain_name: "my-domain".to_string(),
        };
        assert_eq!(args.domain_name, "my-domain");
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "DomainStatus": {
                "DomainId": "123456789012/my-domain",
                "DomainName": "my-domain",
                "ARN": "arn:aws:es:us-east-1:123456789012:domain/my-domain",
                "Created": true,
                "Deleted": false,
                "Endpoint": "search-my-domain.us-east-1.es.amazonaws.com",
                "EngineVersion": "OpenSearch_2.11",
                "Processing": false,
                "UpgradeProcessing": false,
                "ClusterConfig": {
                    "InstanceType": "t3.small.search",
                    "InstanceCount": 1
                }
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
        let client = aws_sdk_opensearch::Client::new(&config);
        let result = describe_domain(
            &client,
            DescribeDomain {
                domain_name: "my-domain".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let status = &val["domainStatus"];
        assert_eq!(status["domainId"], "123456789012/my-domain");
        assert_eq!(status["domainName"], "my-domain");
        assert_eq!(
            status["arn"],
            "arn:aws:es:us-east-1:123456789012:domain/my-domain"
        );
        assert_eq!(status["created"], true);
        assert_eq!(status["deleted"], false);
        assert_eq!(
            status["endpoint"],
            "search-my-domain.us-east-1.es.amazonaws.com"
        );
        assert_eq!(status["engineVersion"], "OpenSearch_2.11");
        assert_eq!(status["processing"], false);
        assert_eq!(status["upgradeProcessing"], false);
    }
}
