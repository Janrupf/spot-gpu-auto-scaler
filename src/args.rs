use std::path::PathBuf;

#[derive(clap::Parser, Debug, Clone)]
pub struct SgasArgs {
    #[clap(long, env = "SGAS_KUBE_CONFIG", help = "Path to kube config file")]
    pub kube_config: Option<PathBuf>,

    #[clap(long, env = "SGAS_KUBE_CONTEXT", help = "Kubernetes context to use")]
    pub kube_context: Option<String>,

    #[clap(flatten)]
    pub rackspace_args: RackspaceArgs
}

#[derive(clap::Parser, Debug, Clone)]
pub struct RackspaceArgs {
    #[clap(long = "rackspace-token", env = "SGAS_RACKSPACE_TOKEN", help = "Rackspace token to use")]
    pub token: String,

    #[clap(long = "rackspace-organization", env = "SGAS_RACKSPACE_ORGANIZATION", help = "Rackspace organization ID to use")]
    pub organization: String,

    #[clap(long = "rackspace-cloudspace", env = "SGAS_RACKSPACE_CLOUDSPACE", help = "Rackspace cloudspace ID to use")]
    pub cloudspace: String,

    #[clap(long = "rackspace-gpu-server-class", env = "SGAS_RACKSPACE_GPU_SERVER_CLASS", help = "Rackspace GPU server class to use")]
    pub gpu_server_class: String,
}