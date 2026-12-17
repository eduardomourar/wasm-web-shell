use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_stacks {
    use super::*;
    use crate::cloudformation::list_stacks::{ListStacks, list_stacks};

    #[test]
    fn args_default() {
        let args = ListStacks {
            stack_status_filter: None,
            next_token: None,
        };
        assert!(args.stack_status_filter.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListStacksResponse xmlns="http://cloudformation.amazonaws.com/doc/2010-05-15/">
    <ListStacksResult>
        <StackSummaries></StackSummaries>
    </ListStacksResult>
    <ResponseMetadata>
        <RequestId>6624a9ca-cd25-4f50-b2a5-7ba65bf07453</RequestId>
    </ResponseMetadata>
</ListStacksResponse>"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::AwsQuery,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudformation::Client::new(&config);
        let result = list_stacks(
            &client,
            ListStacks {
                stack_status_filter: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["stackSummaries"].as_array().unwrap().len(), 0);
    }

    #[async_test]
    async fn list_with_results() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListStacksResponse xmlns="http://cloudformation.amazonaws.com/doc/2010-05-15/">
    <ListStacksResult>
        <StackSummaries>
            <member>
                <StackId>arn:aws:cloudformation:us-east-1:123456789012:stack/my-stack/abc123</StackId>
                <StackName>my-stack</StackName>
                <TemplateDescription>Example template</TemplateDescription>
                <CreationTime>2024-01-01T00:00:00Z</CreationTime>
                <LastUpdatedTime>2024-01-02T00:00:00Z</LastUpdatedTime>
                <StackStatus>CREATE_COMPLETE</StackStatus>
                <StackStatusReason>Stack creation completed</StackStatusReason>
            </member>
        </StackSummaries>
        <NextToken>next-page-token</NextToken>
    </ListStacksResult>
    <ResponseMetadata>
        <RequestId>6624a9ca-cd25-4f50-b2a5-7ba65bf07453</RequestId>
    </ResponseMetadata>
</ListStacksResponse>"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::AwsQuery,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudformation::Client::new(&config);
        let result = list_stacks(
            &client,
            ListStacks {
                stack_status_filter: Some(vec!["CREATE_COMPLETE".to_string()]),
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let stacks = val["stackSummaries"].as_array().unwrap();
        assert_eq!(stacks.len(), 1);
        assert_eq!(stacks[0]["stackName"], "my-stack");
        assert_eq!(stacks[0]["stackStatus"], "CREATE_COMPLETE");
        assert_eq!(val["nextToken"], "next-page-token");
    }
}

mod describe_stacks {
    use super::*;
    use crate::cloudformation::describe_stacks::{DescribeStacks, describe_stacks};

    #[test]
    fn args_default() {
        let args = DescribeStacks { stack_name: None };
        assert!(args.stack_name.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let xml_resp = r#"<?xml version="1.0" encoding="UTF-8"?>
<DescribeStacksResponse xmlns="http://cloudformation.amazonaws.com/doc/2010-05-15/">
    <DescribeStacksResult>
        <Stacks>
            <member>
                <StackId>arn:aws:cloudformation:us-east-1:123456789012:stack/my-stack/abc123</StackId>
                <StackName>my-stack</StackName>
                <Description>Example stack</Description>
                <Parameters>
                    <member>
                        <ParameterKey>EnvType</ParameterKey>
                        <ParameterValue>prod</ParameterValue>
                    </member>
                </Parameters>
                <CreationTime>2024-01-01T00:00:00Z</CreationTime>
                <LastUpdatedTime>2024-01-02T00:00:00Z</LastUpdatedTime>
                <StackStatus>CREATE_COMPLETE</StackStatus>
                <DisableRollback>false</DisableRollback>
                <Outputs>
                    <member>
                        <OutputKey>BucketName</OutputKey>
                        <OutputValue>my-bucket</OutputValue>
                        <Description>The bucket name</Description>
                    </member>
                </Outputs>
                <Tags>
                    <member>
                        <Key>Environment</Key>
                        <Value>prod</Value>
                    </member>
                </Tags>
                <RoleARN>arn:aws:iam::123456789012:role/my-role</RoleARN>
                <EnableTerminationProtection>true</EnableTerminationProtection>
            </member>
        </Stacks>
    </DescribeStacksResult>
    <ResponseMetadata>
        <RequestId>6624a9ca-cd25-4f50-b2a5-7ba65bf07453</RequestId>
    </ResponseMetadata>
</DescribeStacksResponse>"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                xml_resp,
                SmithyProtocol::AwsQuery,
            ))
            .build()
            .await;
        let client = aws_sdk_cloudformation::Client::new(&config);
        let result = describe_stacks(
            &client,
            DescribeStacks {
                stack_name: Some("my-stack".to_string()),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let stacks = val["stacks"].as_array().unwrap();
        assert_eq!(stacks.len(), 1);
        let stack = &stacks[0];
        assert_eq!(stack["stackName"], "my-stack");
        assert_eq!(stack["stackStatus"], "CREATE_COMPLETE");
        assert_eq!(stack["parameters"][0]["parameterKey"], "EnvType");
        assert_eq!(stack["outputs"][0]["outputKey"], "BucketName");
        assert_eq!(stack["tags"][0]["key"], "Environment");
        assert_eq!(stack["roleArn"], "arn:aws:iam::123456789012:role/my-role");
        assert_eq!(stack["enableTerminationProtection"], true);
    }
}
