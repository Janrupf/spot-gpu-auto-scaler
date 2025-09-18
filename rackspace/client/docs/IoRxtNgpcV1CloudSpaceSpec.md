# IoRxtNgpcV1CloudSpaceSpec

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ha_control_plane** | Option<**bool**> | Set to Enable control plane HA and setting HACount | [optional][default to false]
**bid_requests** | Option<**Vec<String>**> | Contains a list of SpotNodePool requests | [optional][readonly]
**cloud** | Option<**String**> | Cloud describes to which Cloud the CloudSpace belongs to. Cloud is required if deploymentType=gen1 | [optional][default to default]
**cluster_ref** | Option<[**models::IoRxtNgpcV1CloudSpaceSpecClusterRef**](io_rxt_ngpc_v1_CloudSpace_spec_clusterRef.md)> |  | [optional]
**cni** | Option<**String**> | CNI specifies the Container Network Interface (CNI) to be used. Supported values: calico, cilium, byocni | [optional]
**deployment_type** | Option<**String**> | DeploymentType specifies which deploymentType the CloudSpace should use. options: gen1 - PMK/legacy type, gen2 - CAPI based | [optional][readonly]
**kubernetes_version** | **String** | KubernetesVersion specifies the version of Kubernetes to deploy. | 
**networks** | Option<[**Vec<models::IoRxtNgpcV1CloudSpaceSpecNetworksInner>**](io_rxt_ngpc_v1_CloudSpace_spec_networks_inner.md)> | Networks contain the configuration of the VM networks in this CloudSpace. | [optional][readonly]
**on_demand_requests** | Option<**Vec<String>**> | Contains a list of OnDemand requests | [optional][readonly]
**region** | **String** | Region specifies the region which the CloudSpace should be in. | 
**servers** | Option<[**Vec<models::IoRxtNgpcV1CloudSpaceSpecServersInner>**](io_rxt_ngpc_v1_CloudSpace_spec_servers_inner.md)> | Servers contains the requested set of servers for this CloudSpace. | [optional][readonly]
**r#type** | Option<**String**> | Type of CloudSpace | [optional][readonly]
**webhook** | Option<**String**> | Optional webhook that will be invoked when Servers of this CloudSpace are released | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


