use std::collections::HashMap;
use std::fmt::Display;
use crate::error::SgasError;
use std::time::Duration;
use tokio::time::Instant;
use uuid::Uuid;
use rackspace_openapi::apis::oauth_token_api::GetoauthtokenError;

const API_V1: &str = "ngpc.rxt.io/v1";

mod rackspace {
    pub use rackspace_openapi::apis::*;
    pub use rackspace_openapi::models::*;
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct NodepoolAutoscaling {
    min: u32,
    max: u32,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct BidPrice {
    pub dollars: u32,
    pub milli_cents: u16,
}

impl BidPrice {
    pub const fn new(dollars: u32, milli_cents: u16) -> Self {
        assert!(milli_cents < 1000);
        Self { dollars, milli_cents }
    }
}

impl Display for BidPrice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.milli_cents == 0 {
            write!(f, "{}", self.dollars)
        } else {
            write!(f, "{}.{:03}", self.dollars, self.milli_cents)
        }
    }
}

pub type SpotNodePool = rackspace::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool;

#[derive(Debug)]
pub struct RackspaceClient {
    refresh_token: String,

    organization: String,
    cloudspace: String,

    namespace: String,

    token_valid_until: Instant,

    configuration: rackspace::configuration::Configuration,
}

impl RackspaceClient {
    pub fn new(refresh_token: String, organization: String, cloudspace: String) -> Self {
        Self {
            refresh_token,
            token_valid_until: Instant::now() - Duration::from_secs(1),
            organization,
            cloudspace,
            namespace: "".to_string(),
            configuration: rackspace::configuration::Configuration {
                base_path: "https://spot.rackspace.com".to_string(),
                client: reqwest::Client::new(),
                ..Default::default()
            },
        }
    }

    pub async fn login(&mut self) -> Result<(), SgasError> {
        let configuration = rackspace::configuration::Configuration {
            base_path: "https://login.spot.rackspace.com".to_string(),
            client: self.configuration.client.clone(),
            ..Default::default()
        };

        let token_response = match rackspace::oauth_token_api::getoauthtoken(
            &configuration,
            "application/x-www-form-urlencoded",
            Some("mwG3lUMV8KyeMqHe4fJ5Bb3nM1vBvRNa"),
            Some("refresh_token"),
            Some(self.refresh_token.as_ref()),
        )
            .await {
            Ok(v) => v,
            Err(err) => {
                return Err(match err {
                    rackspace::Error::<GetoauthtokenError>::ResponseError(content) => {
                        SgasError::RackspaceApiError(format!("Failed to get OAuth token: HTTP {}", content.status).into())
                    }
                    _ => SgasError::from(err),
                });
            }
        };

        let Some(id_token) = token_response.id_token else {
            return Err(SgasError::RackspaceApiError(
                "No id token received".to_string().into(),
            ));
        };

        self.configuration.api_key = Some(rackspace::configuration::ApiKey {
            prefix: "Bearer".to_string().into(),
            key: id_token,
        });

        if let Some(expires_in) = token_response.expires_in {
            self.token_valid_until = Instant::now() + Duration::from_secs(expires_in as u64 - 60);
        } else {
            self.token_valid_until = Instant::now() + Duration::from_secs(3600 - 60);
        }

        Ok(())
    }

    pub async fn auto_configure(&mut self) -> Result<(), SgasError> {
        let organization_meta = self
            .guard_logged_in(async move |this| {
                let response = rackspace::organization_api_api::helper_getorganizationslist(
                    &this.configuration,
                )
                .await?;

                if let Some(organizations) = response.organizations {
                    for organization in organizations {
                        if organization.name.as_deref() == Some(this.organization.as_ref()) {
                            return Ok(organization.metadata);
                        }
                    }
                }

                Ok(None)
            })
            .await?;

        let organization_meta = match organization_meta {
            Some(v) => v,
            None => {
                return Err(SgasError::RackspaceApiError(
                    format!("Organization '{}' not found", self.organization).into(),
                ));
            }
        };

        match organization_meta.namespace {
            Some(v) => self.namespace = v,
            None => {
                return Err(SgasError::RackspaceApiError(
                    format!("Organization '{}' has no namespace", self.organization).into(),
                ));
            }
        }

        let organization_meta = self
            .guard_logged_in(async move |this| {
                let response =
                    rackspace::cloudspace_api::list_ngpc_rxt_io_v1_namespaced_cloud_space(
                        &this.configuration,
                        &this.namespace,
                    )
                    .await?;

                for cloudspace in response.items {
                    if cloudspace
                        .metadata
                        .and_then(|metadata| metadata.name)
                        .as_deref()
                        == Some(this.cloudspace.as_ref())
                    {
                        return Ok(Some(()));
                    }
                }

                Ok(None)
            })
            .await?;

        if organization_meta.is_none() {
            return Err(SgasError::RackspaceApiError(
                format!("Cloudspace '{}' not found in organization '{}'", self.cloudspace, self.organization).into(),
            ));
        }

        tracing::info!("Using {}/{}", self.namespace, self.cloudspace);

        Ok(())
    }

    pub async fn create_node_pool(
        &mut self,
        name: Uuid,
        autoscaling: Option<NodepoolAutoscaling>,
        bid_price: BidPrice,
        desired: u32,
        server_class: impl AsRef<str>,
        annotations: &HashMap<String, String>
    ) -> Result<(), SgasError> {
        self.guard_logged_in(async move |this| {
            rackspace::spot_node_pool_api::create_ngpc_rxt_io_v1_namespaced_spot_node_pool(
                &this.configuration,
                &this.namespace,
                rackspace::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool {
                    api_version: Some(API_V1.to_owned()),
                    kind: Some("SpotNodePool".to_owned()),
                    metadata: Some(Box::new(
                        rackspace::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodObjectMeta {
                            name: Some(name.to_string()),
                            namespace: Some(this.namespace.clone()),
                            annotations: Some(serde_json::to_value(annotations).unwrap()),
                            ..Default::default()
                        }
                    )),
                    spec: Some(Box::new(
                        rackspace::IoRxtNgpcV1SpotNodePoolSpec {
                            cloud_space: this.cloudspace.clone(),
                            server_class: server_class.as_ref().to_owned(),
                            bid_price: bid_price.to_string(),
                            desired: desired as _,
                            autoscaling: Some(Box::new(autoscaling.map(|a| rackspace::IoRxtNgpcV1SpotNodePoolSpecAutoscaling {
                                enabled: true,
                                min_nodes: Some(a.min as _),
                                max_nodes: Some(a.max as _),
                            }).unwrap_or_default())),
                            ..Default::default()
                        }
                    )),
                    status: None,
                }
            ).await?;

            Ok(())
        }).await
    }

    pub async fn list_node_pools(&mut self) -> Result<Vec<SpotNodePool>, SgasError> {
        self.guard_logged_in(async move |this| {
            let response = rackspace::spot_node_pool_api::list_ngpc_rxt_io_v1_namespaced_spot_node_pool(
                &this.configuration,
                &this.namespace,
            )
            .await?;

            Ok(response.items)
        }).await
    }

    pub async fn delete_node_pool(&mut self, name: Uuid) -> Result<(), SgasError> {
        self.guard_logged_in(async move |this| {
            rackspace::spot_node_pool_by_name_api::delete_ngpc_rxt_io_v1_namespaced_spot_node_pool(
                &this.configuration,
                &name.to_string(),
                &this.namespace,
            ).await?;

            Ok(())
        }).await
    }

    async fn guard_logged_in<R, T>(
        &mut self,
        mut executor: impl for<'a> AsyncFnMut(&'a mut Self) -> Result<R, rackspace::Error<T>>,
    ) -> Result<R, SgasError>
    where
        T: Send + Sync + std::fmt::Debug + 'static,
    {
        if Instant::now() >= self.token_valid_until {
            self.login().await?;
        }

        let result = executor(self).await;

        match result {
            Ok(v) => Ok(v),
            Err(rackspace::Error::<T>::ResponseError(content))
                if content.status.as_u16() == 401 =>
            {
                self.login().await?;
                executor(self).await.map_err(SgasError::from)
            }
            Err(e) => Err(SgasError::from(e)),
        }
    }
}
