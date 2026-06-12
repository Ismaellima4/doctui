use bollard::Docker;

/// Connect to the local Docker daemon via its default Unix socket.
pub fn connect() -> Result<Docker, Box<dyn std::error::Error>> {
    Ok(Docker::connect_with_local_defaults()?)
}
