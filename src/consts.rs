pub const CLI_PROGRAM_NAME: &str = "agentbox";
pub const OCELOT_CONFIG_PATH: &str = "/etc/agentbox/ocelot.yaml";
pub const SERVE_MARKER_PREFIX: &str = "/var/tmp/agentbox-serve-";
pub const CONTAINER_LOOPBACK: &str = "127.0.0.1";
/// Fixed port used by agent servers inside the container. The host side is
/// published on an OS-assigned ephemeral port to allow multiple projects.
pub const SERVER_PORT: u16 = 4096;
