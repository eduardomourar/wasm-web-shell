use crate::test_utils::{
    SmithyProtocol, TestConfigBuilder, async_test, replay_event, replay_event_with_protocol,
};

mod list_clusters {
    use super::*;
    use crate::ecs::list_clusters::{ListClusters, list_clusters};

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
        let json_resp = r#"{"clusterArns":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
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
        assert_eq!(val["clusterArns"].as_array().unwrap().len(), 0);
    }
}

mod list_services {
    use super::*;
    use crate::ecs::list_services::{ListServices, list_services};

    #[test]
    fn args_default() {
        let args = ListServices {
            cluster: None,
            launch_type: None,
            max_results: None,
            next_token: None,
            resource_management_type: None,
            scheduling_strategy: None,
        };
        assert!(args.resource_management_type.is_none());
        assert!(args.scheduling_strategy.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"serviceArns":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
        let result = list_services(
            &client,
            ListServices {
                cluster: None,
                launch_type: None,
                max_results: None,
                next_token: None,
                resource_management_type: None,
                scheduling_strategy: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["serviceArns"].as_array().unwrap().len(), 0);
    }
}

mod list_tasks {
    use super::*;
    use crate::ecs::list_tasks::{ListTasks, list_tasks};

    #[test]
    fn args_default() {
        let args = ListTasks {
            cluster: None,
            container_instance: None,
            daemon_name: None,
            desired_status: None,
            family: None,
            launch_type: None,
            max_results: None,
            next_token: None,
            service_name: None,
            started_by: None,
        };
        assert!(args.cluster.is_none());
        assert!(args.service_name.is_none());
    }

    #[async_test]
    async fn list_empty() {
        let json_resp = r#"{"taskArns":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event(200, json_resp))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
        let result = list_tasks(
            &client,
            ListTasks {
                cluster: None,
                container_instance: None,
                daemon_name: None,
                desired_status: None,
                family: None,
                launch_type: None,
                max_results: None,
                next_token: None,
                service_name: None,
                started_by: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        assert_eq!(val["taskArns"].as_array().unwrap().len(), 0);
    }
}

mod describe_clusters {
    use super::*;
    use crate::ecs::describe_clusters::{DescribeClusters, describe_clusters};

    #[test]
    fn args_default() {
        let args = DescribeClusters {
            clusters: None,
            include: None,
        };
        assert!(args.clusters.is_none());
        assert!(args.include.is_none());
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"clusters":[{"clusterName":"default","clusterArn":"arn:aws:ecs:us-east-1:123456789012:cluster/default","status":"ACTIVE"}],"failures":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
        let result = describe_clusters(
            &client,
            DescribeClusters {
                clusters: None,
                include: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let clusters = val["clusters"].as_array().unwrap();
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0]["clusterName"], "default");
    }
}

mod describe_services {
    use super::*;
    use crate::ecs::describe_services::{DescribeServices, describe_services};

    #[test]
    fn args_default() {
        let args = DescribeServices {
            services: vec!["my-service".to_string()],
            cluster: None,
            include: None,
        };
        assert_eq!(args.services, vec!["my-service".to_string()]);
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"services":[{"serviceName":"my-service","serviceArn":"arn:aws:ecs:us-east-1:123456789012:service/default/my-service","status":"ACTIVE"}],"failures":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
        let result = describe_services(
            &client,
            DescribeServices {
                services: vec!["my-service".to_string()],
                cluster: None,
                include: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let services = val["services"].as_array().unwrap();
        assert_eq!(services.len(), 1);
        assert_eq!(services[0]["serviceName"], "my-service");
    }
}

mod describe_tasks {
    use super::*;
    use crate::ecs::describe_tasks::{DescribeTasks, describe_tasks};

    #[test]
    fn args_default() {
        let args = DescribeTasks {
            tasks: vec!["my-task".to_string()],
            cluster: None,
            include: None,
        };
        assert_eq!(args.tasks, vec!["my-task".to_string()]);
    }

    #[async_test]
    async fn describe_success() {
        let json_resp = r#"{"tasks":[{"taskArn":"arn:aws:ecs:us-east-1:123456789012:task/default/my-task","lastStatus":"RUNNING"}],"failures":[]}"#;
        let config = TestConfigBuilder::new()
            .replay_event(replay_event_with_protocol(
                200,
                json_resp,
                SmithyProtocol::AwsJson1_1,
            ))
            .build()
            .await;
        let client = aws_sdk_ecs::Client::new(&config);
        let result = describe_tasks(
            &client,
            DescribeTasks {
                tasks: vec!["my-task".to_string()],
                cluster: None,
                include: None,
            },
        )
        .await;
        assert!(result.is_ok());
        let val = result.unwrap();
        let tasks = val["tasks"].as_array().unwrap();
        assert_eq!(tasks.len(), 1);
        assert!(tasks[0]["taskArn"].as_str().unwrap().contains("my-task"));
    }
}
