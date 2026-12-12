use anyhow::{Error, Result};
use aws_sdk_codebuild::Client;
use aws_sdk_codebuild::types::Project;
use clap::Args;

#[derive(Debug, Clone, Args)]
pub struct BatchGetProjects {
    #[arg(long, required = true, num_args = 1..)]
    pub names: Vec<String>,
}

fn project_to_json(project: &Project) -> serde_json::Value {
    serde_json::json!({
        "name": project.name(),
        "arn": project.arn(),
        "description": project.description(),
        "source": project.source().map(|source| serde_json::json!({
            "type": source.r#type().as_str(),
            "location": source.location(),
        })),
        "artifacts": project.artifacts().map(|artifacts| serde_json::json!({
            "type": artifacts.r#type().as_str(),
            "location": artifacts.location(),
        })),
        "environment": project.environment().map(|environment| serde_json::json!({
            "type": environment.r#type().as_str(),
            "image": environment.image(),
            "computeType": environment.compute_type().as_str(),
        })),
        "serviceRole": project.service_role(),
        "created": project.created().map(|value| value.secs()),
        "lastModified": project.last_modified().map(|value| value.secs()),
    })
}

pub(crate) async fn batch_get_projects(
    client: &Client,
    args: BatchGetProjects,
) -> Result<serde_json::Value, Error> {
    tracing::debug!("Preparing `BatchGetProjects` operation to AWS SDK");
    let resp = client
        .batch_get_projects()
        .set_names(Some(args.names))
        .send()
        .await
        .map_err(anyhow::Error::from)?;
    Ok(serde_json::json!({
        "projects": resp.projects().iter().map(project_to_json).collect::<Vec<_>>(),
        "projectsNotFound": resp.projects_not_found(),
    }))
}
