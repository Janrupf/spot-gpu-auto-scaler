use k8s_openapi::api::core::v1::Pod;
use kube::ResourceExt;
use kube::core::ObjectList;
use kube::runtime::watcher::Event;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::str::FromStr;
use serde_json::Value;
use uuid::Uuid;
use crate::error::SgasError;
use crate::rackspace::{BidPrice, RackspaceClient};

const MANAGED_BY: &str = "sgas";

#[derive(Debug, Clone)]
struct KeyedPod {
    pod: Pod,
    uid: String,
}

impl PartialEq<Self> for KeyedPod {
    fn eq(&self, other: &Self) -> bool {
        self.uid == other.uid
    }
}
impl Eq for KeyedPod {}

impl Hash for KeyedPod {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.uid.hash(state);
    }
}

#[derive(Debug)]
pub struct SgasState {
    pods: HashSet<KeyedPod>,
    gpu_node_pool: Option<Uuid>,
    rackspace_client: RackspaceClient,
    gpu_server_class: String,
}

impl SgasState {
    pub async fn initialize(mut rackspace_client: RackspaceClient, gpu_server_class: String) -> Result<Self, SgasError> {
       let managed_node_pools = rackspace_client.list_node_pools().await?
            .into_iter()
            .filter_map(|pool| pool.metadata)
            .filter_map(|metadata | {
                let name = metadata.name;
                let annotations = metadata.annotations;

                name.and_then(|v| annotations.map(|n| (v, n)))
            })
            .filter_map(|(name, annotations)| match annotations {
                Value::Object(mut annotations) => annotations.remove("app.kubernetes.io/managed-by").map(|v| (name, v)),
                _ => None,
            })
            .filter_map(|(name, managed_by)| match managed_by {
                Value::String(s) if s == MANAGED_BY => Uuid::parse_str(&name).ok(),
                _ => None,
            })
            .collect::<Vec<_>>();

        let gpu_node_pool = if managed_node_pools.len() > 1 {
            tracing::warn!("Multiple managed node pools found, this is not supported - deleting all and starting over!");

            for pool in managed_node_pools {
                if let Err(err) = rackspace_client.delete_node_pool(pool).await {
                    tracing::error!("Failed to delete node pool {}: {}", pool, err);
                } else {
                    tracing::info!("Deleted node pool {}", pool);
                }
            }

            None
        } else {
            managed_node_pools.into_iter().next()
        };

        tracing::info!("Initialized state with GPU node pool: {:?}", gpu_node_pool);

        Ok(Self {
            pods: HashSet::new(),
            gpu_node_pool,
            rackspace_client,
            gpu_server_class
        })
    }

    pub async fn handle_pod_event(&mut self, event: Event<Pod>) {
        match event {
            Event::Apply(v) => {
                self.add_pod(v).await;
            }

            Event::Delete(v) => {
                self.remove_pod(v);
            }
            Event::Init => {}
            Event::InitApply(v) => {
                self.add_pod(v).await;
            }
            Event::InitDone => {
                tracing::info!("Initial pod sync done, {} pods tracked", self.pods.len());
            }
        }
    }

    pub async fn reconcile_after_silence(&mut self, pods: ObjectList<Pod>) {
        let mut new_pods = HashSet::new();
        for pod in pods.items {
            if let Some(pod) = Self::key_pod(pod) {
                new_pods.insert(pod);
            }
        }

        // Find pods to remove
        let to_remove: Vec<_> = self.pods.difference(&new_pods).cloned().collect();
        let to_add: Vec<_> = new_pods.difference(&self.pods).cloned().collect();

        for pod in to_remove {
            self.remove_pod(pod.pod);
        }

        // Find pods to add
        for pod in to_add {
            self.add_pod(pod.pod).await;
        }

        tracing::info!("Reconciled pods, now tracking {} pods", self.pods.len());

        self.reconcile_gpu_pool(self.has_gpu_pod()).await;
    }

    async fn add_pod(&mut self, pod: Pod) {
        if let Some(pod) = Self::key_pod(pod) {
            let is_gpu_pod = Self::is_gpu_pod(&pod.pod);
            if self.pods.insert(pod) {
                if is_gpu_pod {
                    self.reconcile_gpu_pool(true).await;
                }
            }
        }
    }

    async fn reconcile_gpu_pool(&mut self, is_required: bool) {
        match (is_required, self.gpu_node_pool) {
            (true, None) => {
                tracing::debug!("GPU pods detected, creating GPU node pool");
                // Need to create GPU node pool
                
                let gpu_node_pool = Uuid::new_v4();
                
                let mut annotations = HashMap::new();
                annotations.insert("app.kubernetes.io/managed-by".to_string(), MANAGED_BY.to_string());

                match self.rackspace_client.create_node_pool(
                    gpu_node_pool,
                    None,
                    BidPrice::new(1, 200),
                    1,
                    &self.gpu_server_class,
                    &annotations
                ).await {
                    Ok(()) => {
                        self.gpu_node_pool = Some(gpu_node_pool);
                        tracing::info!("Created GPU node pool {}", gpu_node_pool);
                    }
                    Err(err) => {
                        tracing::error!("Failed to create GPU node pool: {}", err);
                    }
                }
            }
            (false, Some(gpu_node_pool)) => {
                tracing::debug!("No GPU pods remaining, deleting GPU node pool {}", gpu_node_pool);
                
                match self.rackspace_client.delete_node_pool(gpu_node_pool).await {
                    Ok(()) => {
                        self.gpu_node_pool = None;
                        tracing::info!("Deleted GPU node pool {}", gpu_node_pool);
                    }
                    Err(v) => {
                        tracing::error!("Failed to delete GPU node pool {}: {}", gpu_node_pool, v);
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_pod(&mut self, pod: Pod) {
        if let Some(pod) = Self::key_pod(pod) {
            self.pods.remove(&pod);
        }
    }

    fn has_gpu_pod(&self) -> bool {
        self.pods.iter()
            .any(|v| Self::is_gpu_pod(&v.pod))
    }

    fn is_gpu_pod(pod: &Pod) -> bool {
        pod.spec.as_ref()
            .and_then(|spec| spec.containers.iter().find(|container| {
                container.resources.as_ref()
                    .and_then(|resources| resources.requests.as_ref())
                    .and_then(|requests| requests.get("nvidia.com/gpu"))
                    .map_or(false, |q| match u32::from_str(&q.0) {
                        Ok(v) => v > 0,
                        Err(_) => true, // If we can't parse it, assume it's non-zero
                    })
            }))
            .is_some()
    }

    fn key_pod(pod: Pod) -> Option<KeyedPod> {
        let uid = &pod.metadata.uid;
        match uid {
            None => {
                tracing::warn!("Pod {} has no UID, skipping", pod.name_any());
                None
            }
            Some(v) => Some(KeyedPod {
                uid: v.clone(),
                pod,
            }),
        }
    }
}
