use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_certificates {
    use super::*;
    use crate::acm::list_certificates::{ListCertificates, list_certificates};

    #[test]
    fn args_default() {
        let args = ListCertificates {
            certificate_statuses: None,
            max_items: None,
            next_token: None,
        };
        assert!(args.certificate_statuses.is_none());
        assert!(args.max_items.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"CertificateSummaryList":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_acm::Client::new(&config);
        let result = list_certificates(
            &client,
            ListCertificates {
                certificate_statuses: None,
                max_items: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["certificateSummaryList"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let json_resp = r#"{
            "CertificateSummaryList": [
                {
                    "CertificateArn": "arn:aws:acm:us-east-2:123456789012:certificate/12345678-1234-1234-1234-123456789012",
                    "DomainName": "example.com",
                    "Status": "ISSUED",
                    "Type": "AMAZON_ISSUED",
                    "InUse": true,
                    "NotBefore": 1700000000,
                    "NotAfter": 1750000000,
                    "CreatedAt": 1690000000
                }
            ],
            "NextToken": "next-page-token"
        }"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_acm::Client::new(&config);
        let result = list_certificates(
            &client,
            ListCertificates {
                certificate_statuses: Some(vec!["ISSUED".to_string()]),
                max_items: Some(10),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let certs = val["certificateSummaryList"].as_array().unwrap();
        assert_eq!(certs.len(), 1);
        assert_eq!(
            certs[0]["certificateArn"],
            "arn:aws:acm:us-east-2:123456789012:certificate/12345678-1234-1234-1234-123456789012"
        );
        assert_eq!(certs[0]["domainName"], "example.com");
        assert_eq!(certs[0]["status"], "ISSUED");
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod describe_certificate {
    use super::*;
    use crate::acm::describe_certificate::{DescribeCertificate, describe_certificate};

    #[test]
    fn args_default() {
        let args = DescribeCertificate {
            certificate_arn: "arn:aws:acm:us-east-2:123456789012:certificate/test".to_string(),
        };
        assert_eq!(
            args.certificate_arn,
            "arn:aws:acm:us-east-2:123456789012:certificate/test"
        );
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{
            "Certificate": {
                "CertificateArn": "arn:aws:acm:us-east-2:123456789012:certificate/12345678-1234-1234-1234-123456789012",
                "DomainName": "example.com",
                "SubjectAlternativeNames": ["example.com", "www.example.com"],
                "Subject": "CN=example.com",
                "Issuer": "Amazon",
                "Serial": "00:ab:cd",
                "Status": "ISSUED",
                "Type": "AMAZON_ISSUED",
                "KeyAlgorithm": "RSA_2048",
                "SignatureAlgorithm": "SHA256WITHRSA",
                "NotBefore": 1700000000,
                "NotAfter": 1750000000,
                "CreatedAt": 1690000000,
                "IssuedAt": 1690000100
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
        let client = aws_sdk_acm::Client::new(&config);
        let result = describe_certificate(
            &client,
            DescribeCertificate {
                certificate_arn:
                    "arn:aws:acm:us-east-2:123456789012:certificate/12345678-1234-1234-1234-123456789012"
                        .to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let cert = &val["certificate"];
        assert_eq!(cert["domainName"], "example.com");
        assert_eq!(cert["status"], "ISSUED");
        assert_eq!(cert["subjectAlternativeNames"].as_array().unwrap().len(), 2);
        assert_eq!(cert["issuer"], "Amazon");
    }
}
