use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event_with_protocol,
};

mod list_work_groups {
    use super::*;
    use crate::athena::list_work_groups::{ListWorkGroups, list_work_groups};

    #[test]
    fn args_default() {
        let args = ListWorkGroups {
            max_results: None,
            next_token: None,
        };
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"WorkGroups":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_athena::Client::new(&config);
        let result = list_work_groups(
            &client,
            ListWorkGroups {
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["workGroups"].as_array().unwrap().len(), 0);
    }
}

mod get_work_group {
    use super::*;
    use crate::athena::get_work_group::{GetWorkGroup, get_work_group};

    #[test]
    fn args_required() {
        let args = GetWorkGroup {
            work_group: "primary".to_string(),
        };
        assert_eq!(args.work_group, "primary");
    }

    #[async_test]
    async fn get_work_group_ok() {
        let json_resp = r#"{"WorkGroup":{"Name":"primary","State":"ENABLED","Description":"Default workgroup","CreationTime":1700000000.0}}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_athena::Client::new(&config);
        let result = get_work_group(
            &client,
            GetWorkGroup {
                work_group: "primary".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["name"], "primary");
        assert_eq!(val["state"], "ENABLED");
        assert_eq!(val["description"], "Default workgroup");
        assert_eq!(val["creationTime"], 1700000000);
    }
}

mod list_query_executions {
    use super::*;
    use crate::athena::list_query_executions::{ListQueryExecutions, list_query_executions};

    #[test]
    fn args_default() {
        let args = ListQueryExecutions {
            work_group: None,
            max_results: None,
            next_token: None,
        };
        assert!(args.work_group.is_none());
        assert!(args.max_results.is_none());
        assert!(args.next_token.is_none());
    }

    #[async_test]
    async fn list_query_executions_ok() {
        let json_resp = r#"{"QueryExecutionIds":["id-1","id-2"]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_athena::Client::new(&config);
        let result = list_query_executions(
            &client,
            ListQueryExecutions {
                work_group: None,
                max_results: None,
                next_token: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["queryExecutionIds"].as_array().unwrap().len(), 2);
    }
}

mod get_query_execution {
    use super::*;
    use crate::athena::get_query_execution::{GetQueryExecution, get_query_execution};

    #[test]
    fn args_required() {
        let args = GetQueryExecution {
            query_execution_id: "query-1".to_string(),
        };
        assert_eq!(args.query_execution_id, "query-1");
    }

    #[async_test]
    async fn get_query_execution_ok() {
        let json_resp = r#"{"QueryExecution":{"QueryExecutionId":"query-1","Query":"SELECT 1","StatementType":"DML","WorkGroup":"primary","Status":{"State":"SUCCEEDED","SubmissionDateTime":1700000000.0,"CompletionDateTime":1700000010.0}}}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_athena::Client::new(&config);
        let result = get_query_execution(
            &client,
            GetQueryExecution {
                query_execution_id: "query-1".to_string(),
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["queryExecution"]["queryExecutionId"], "query-1");
        assert_eq!(val["queryExecution"]["query"], "SELECT 1");
        assert_eq!(val["queryExecution"]["statementType"], "DML");
        assert_eq!(val["queryExecution"]["workGroup"], "primary");
        assert_eq!(val["queryExecution"]["status"]["state"], "SUCCEEDED");
        assert_eq!(
            val["queryExecution"]["status"]["submissionDateTime"],
            1700000000
        );
        assert_eq!(
            val["queryExecution"]["status"]["completionDateTime"],
            1700000010
        );
    }
}
