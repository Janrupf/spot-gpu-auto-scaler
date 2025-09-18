mod args;
mod error;
mod rackspace;
mod state;

use crate::args::SgasArgs;
use crate::rackspace::RackspaceClient;
use crate::state::SgasState;
use clap::Parser;
use futures::{FutureExt, StreamExt};
use k8s_openapi::api::core::v1::Pod;
use kube::config::{KubeConfigOptions, Kubeconfig};
use kube::runtime::{WatchStreamExt, watcher};
use kube::{Api, Client, Config};
use std::process::{ExitCode, Termination};
use std::time::Duration;
use tokio::time::Instant;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

fn main() -> impl Termination {
    tracing_subscriber::registry()
        .with(tracing_subscriber::filter::EnvFilter::from_env("SGAS_LOG"))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let args = SgasArgs::parse();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build();

    let runtime = match runtime {
        Err(e) => {
            tracing::error!("Failed to create Tokio runtime: {}", e);
            std::process::exit(1);
        }
        Ok(v) => v,
    };

    runtime.block_on(async_main(args))
}

async fn async_main(args: SgasArgs) -> impl Termination {
    let config = if args.kube_config.is_some() || args.kube_context.is_some() {
        let kube_config = match args.kube_config {
            Some(kube_config_path) => match Kubeconfig::read_from(&kube_config_path) {
                Ok(v) => v,
                Err(err) => {
                    tracing::error!(
                        "Failed to read kubeconfig from {}: {}",
                        kube_config_path.display(),
                        err
                    );
                    return ExitCode::FAILURE;
                }
            },
            None => match Kubeconfig::read() {
                Ok(v) => v,
                Err(err) => {
                    tracing::error!("Failed to read kubeconfig: {}", err);
                    return ExitCode::FAILURE;
                }
            },
        };

        let mut kube_config_options = KubeConfigOptions::default();
        kube_config_options.context = args.kube_context;

        match Config::from_custom_kubeconfig(kube_config, &kube_config_options).await {
            Ok(v) => v,
            Err(err) => {
                tracing::error!("Failed to create kube config: {}", err);
                return ExitCode::FAILURE;
            }
        }
    } else {
        match Config::infer().await {
            Ok(v) => v,
            Err(err) => {
                tracing::error!("Failed to infer kube config: {}", err);
                return ExitCode::FAILURE;
            }
        }
    };

    let client = match Client::try_from(config) {
        Ok(v) => v,
        Err(err) => {
            tracing::error!("Failed to create kube client: {}", err);
            return ExitCode::FAILURE;
        }
    };

    match client.apiserver_version().await {
        Ok(v) => {
            tracing::info!(
                "Connected to Kubernetes API server version: {}",
                v.git_version
            );
        }
        Err(v) => {
            tracing::error!("Failed to connect to Kubernetes API server: {}", v);
            return ExitCode::FAILURE;
        }
    }

    let mut rackspace_client = RackspaceClient::new(
        args.rackspace_args.token,
        args.rackspace_args.organization,
        args.rackspace_args.cloudspace,
    );

    if let Err(err) = rackspace_client.auto_configure().await {
        tracing::error!("Failed to initialize Rackspace client: {}", err);
        return ExitCode::FAILURE;
    }

    let pod_api: Api<Pod> = Api::all(client);

    let stream =
        watcher(pod_api.clone(), watcher::Config::default().any_semantic()).default_backoff();

    let mut stream = std::pin::pin!(stream);
    let mut ticker = tokio::time::interval_at(
        Instant::now() + Duration::from_secs(5),
        Duration::from_secs(60),
    );
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let mut state =
        match SgasState::initialize(rackspace_client, args.rackspace_args.gpu_server_class).await {
            Ok(v) => v,
            Err(err) => {
                tracing::error!("Failed to initialize state: {}", err);
                return ExitCode::FAILURE;
            }
        };

    loop {
        futures::select! {
            event = stream.next().fuse() => match event {
                None => {
                    tracing::error!("Pod watcher stream ended unexpectedly");
                    return ExitCode::FAILURE;
                },
                Some(Ok(event)) => {
                    state.handle_pod_event(event).await;
                },
                Some(Err(err)) => {
                    tracing::error!("Error watching pods: {}", err);
                    return ExitCode::FAILURE;
                }
            },
            _ = ticker.tick().fuse() => {
                tracing::trace!("60 seconds passed, reconciling now...");

                let all_pods = match pod_api.list(&Default::default()).await {
                    Ok(pods) => pods,
                    Err(err) => {
                        tracing::error!("Failed to list pods for reconciliation: {}", err);
                        return ExitCode::FAILURE;
                    }
                };

                state.reconcile_after_silence(all_pods).await;
            }
        }
    }
}
