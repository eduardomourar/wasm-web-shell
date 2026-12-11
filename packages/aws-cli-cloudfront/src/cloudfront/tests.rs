use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_distributions {
    use super::*;
    use crate::cloudfront::list_distributions::{ListDistributions, list_distributions};

    #[test]
    fn args_default() {
        let args = ListDistributions {
            marker: None,
            max_items: None,
        };
        assert!(args.marker.is_none());
        assert!(args.max_items.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<DistributionList xmlns="http://cloudfront.amazonaws.com/doc/2020-05-31/">
    <IsTruncated>false</IsTruncated>
    <Items></Items>
    <Marker/>
    <MaxItems>100</MaxItems>
    <Quantity>0</Quantity>
</DistributionList>"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::RestXml,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudfront::Client::new(&config);
        let result = list_distributions(
            &client,
            ListDistributions {
                marker: None,
                max_items: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(
            val["distributionList"]["items"].as_array().unwrap().len(),
            0
        );
    }
}

mod get_distribution {
    use super::*;
    use crate::cloudfront::get_distribution::{GetDistribution, get_distribution};

    #[test]
    fn args_default() {
        let args = GetDistribution {
            id: "E1U5RQF7T870K0".to_string(),
        };
        assert_eq!(args.id, "E1U5RQF7T870K0");
    }

    #[async_test]
    async fn get_distribution_ok() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<Distribution xmlns="http://cloudfront.amazonaws.com/doc/2020-05-31/">
    <Id>E1U5RQF7T870K0</Id>
    <ARN>arn:aws:cloudfront::123456789012:distribution/E1U5RQF7T870K0</ARN>
    <Status>Deployed</Status>
    <LastModifiedTime>2023-01-01T00:00:00Z</LastModifiedTime>
    <InProgressInvalidationBatches>0</InProgressInvalidationBatches>
    <DomainName>d111111abcdef8.cloudfront.net</DomainName>
    <DistributionConfig>
        <CallerReference>my-caller-reference</CallerReference>
        <Comment>my distribution</Comment>
        <Enabled>true</Enabled>
        <PriceClass>PriceClass_All</PriceClass>
        <WebACLId>my-web-acl-id</WebACLId>
    </DistributionConfig>
</Distribution>"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::RestXml,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudfront::Client::new(&config);
        let result = get_distribution(
            &client,
            GetDistribution {
                id: "E1U5RQF7T870K0".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["distribution"]["id"], "E1U5RQF7T870K0");
        assert_eq!(val["distribution"]["status"], "Deployed");
        assert_eq!(
            val["distribution"]["distributionConfig"]["priceClass"],
            "PriceClass_All"
        );
        assert_eq!(
            val["distribution"]["distributionConfig"]["webAclId"],
            "my-web-acl-id"
        );
    }
}
