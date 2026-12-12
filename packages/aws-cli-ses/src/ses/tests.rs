use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_identities {
    use super::*;
    use crate::ses::list_identities::{ListIdentities, list_identities};

    #[test]
    fn args_default() {
        let args = ListIdentities {
            identity_type: None,
            max_items: None,
            next_token: None,
        };
        assert!(args.identity_type.is_none());
    }

    #[async_test]
    async fn read_success() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListIdentitiesResponse xmlns="http://ses.amazonaws.com/doc/2010-12-01/">
    <ListIdentitiesResult>
        <Identities>
            <member>example.com</member>
            <member>user@example.com</member>
        </Identities>
        <NextToken>next-token-value</NextToken>
    </ListIdentitiesResult>
    <ResponseMetadata>
        <RequestId>6624a9ca-cd25-4f50-b2a5-7ba65bf07453</RequestId>
    </ResponseMetadata>
</ListIdentitiesResponse>"#;

        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::AwsQuery,
            ))
            .build()
            .await;

        let client = aws_sdk_ses::Client::new(&config);

        let result = list_identities(
            &client,
            ListIdentities {
                identity_type: None,
                max_items: None,
                next_token: None,
            },
        )
        .await
        .unwrap();

        assert_eq!(result["identities"][0], "example.com");
        assert_eq!(result["identities"][1], "user@example.com");
        assert_eq!(result["nextToken"], "next-token-value");
    }
}

mod get_identity_verification_attributes {
    use super::*;
    use crate::ses::get_identity_verification_attributes::{
        GetIdentityVerificationAttributes, get_identity_verification_attributes,
    };

    #[test]
    fn args_default() {
        let args = GetIdentityVerificationAttributes {
            identities: vec!["example.com".to_string()],
        };
        assert_eq!(args.identities.len(), 1);
    }

    #[async_test]
    async fn read_success() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<GetIdentityVerificationAttributesResponse xmlns="http://ses.amazonaws.com/doc/2010-12-01/">
    <GetIdentityVerificationAttributesResult>
        <VerificationAttributes>
            <entry>
                <key>example.com</key>
                <value>
                    <VerificationStatus>Success</VerificationStatus>
                    <VerificationToken>token-value</VerificationToken>
                </value>
            </entry>
        </VerificationAttributes>
    </GetIdentityVerificationAttributesResult>
    <ResponseMetadata>
        <RequestId>6624a9ca-cd25-4f50-b2a5-7ba65bf07453</RequestId>
    </ResponseMetadata>
</GetIdentityVerificationAttributesResponse>"#;

        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::AwsQuery,
            ))
            .build()
            .await;

        let client = aws_sdk_ses::Client::new(&config);

        let result = get_identity_verification_attributes(
            &client,
            GetIdentityVerificationAttributes {
                identities: vec!["example.com".to_string()],
            },
        )
        .await
        .unwrap();

        assert_eq!(
            result["verificationAttributes"]["example.com"]["verificationStatus"],
            "Success"
        );
        assert_eq!(
            result["verificationAttributes"]["example.com"]["verificationToken"],
            "token-value"
        );
    }
}
