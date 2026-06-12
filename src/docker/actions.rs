use bollard::container::{
    ListContainersOptions, LogsOptions, RemoveContainerOptions, StartContainerOptions,
    StopContainerOptions,
};
use bollard::image::{ListImagesOptions, RemoveImageOptions};
use bollard::models::*;
use bollard::Docker;
use futures_util::StreamExt;
use std::collections::HashMap;

/// Fetch the list of containers, optionally including stopped ones.
pub async fn list_containers(docker: &Docker, all: bool) -> Vec<ContainerSummary> {
    let filters: HashMap<String, Vec<String>> = HashMap::new();
    docker
        .list_containers(Some(ListContainersOptions {
            all,
            filters,
            ..Default::default()
        }))
        .await
        .unwrap_or_default()
}

/// Fetch the list of local Docker images.
pub async fn list_images(docker: &Docker) -> Vec<ImageSummary> {
    docker
        .list_images(Some(ListImagesOptions::<String> {
            all: false,
            ..Default::default()
        }))
        .await
        .unwrap_or_default()
}

/// Start a container by ID or name.
pub async fn start_container(docker: &Docker, id: &str) {
    let _ = docker
        .start_container(id, None::<StartContainerOptions<String>>)
        .await;
}

/// Stop a running container.
pub async fn stop_container(docker: &Docker, id: &str) {
    let _ = docker
        .stop_container(id, None::<StopContainerOptions>)
        .await;
}

/// Force-remove a container, deleting its associated volumes.
pub async fn remove_container(docker: &Docker, id: &str) {
    let _ = docker
        .remove_container(
            id,
            Some(RemoveContainerOptions {
                force: true,
                v: true,
                link: false,
            }),
        )
        .await;
}

/// Fetch the last `tail` log lines from a container.
pub async fn container_logs(docker: &Docker, id: &str, tail: usize) -> Vec<String> {
    let options = Some(LogsOptions::<String> {
        stdout: true,
        stderr: true,
        tail: tail.to_string(),
        ..Default::default()
    });

    let mut stream = docker.logs(id, options);
    let mut lines = Vec::new();

    while let Some(Ok(chunk)) = stream.next().await {
        let bytes = chunk.to_string().into_bytes();
        let text = String::from_utf8_lossy(&bytes);
        for line in text.lines() {
            lines.push(line.to_string());
        }
    }

    lines
}

/// Force-remove an image from the local store.
pub async fn remove_image(docker: &Docker, id: &str) {
    let _ = docker
        .remove_image(
            id,
            Some(RemoveImageOptions {
                force: true,
                noprune: true,
            }),
            None,
        )
        .await;
}
