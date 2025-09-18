# IoRxtNgpcV1SpotNodePoolSpec

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**autoscaling** | Option<[**models::IoRxtNgpcV1SpotNodePoolSpecAutoscaling**](io_rxt_ngpc_v1_SpotNodePool_spec_autoscaling.md)> |  | [optional]
**bid_price** | **String** | The maximum price you are willing to bid for each server. The bid price must be at least equal to the market  price of the selected serverClass for successful server allocation. Servers will be billed at the market price until the market price reaches the bid price, at which point the servers will be preempted.  | 
**cloud_space** | **String** | The name of the CloudSpace to which the SpotNodePool resource belongs. A CloudSpace with the given name must  exist within the specified namespace. | 
**custom_annotations** | Option<[**serde_json::Value**](.md)> | Custom annotations to be applied to the nodes of SpotNodePool | [optional][readonly]
**custom_labels** | Option<[**serde_json::Value**](.md)> | Custom labels to be applied to the nodes of SpotNodePool | [optional][readonly]
**custom_taints** | Option<[**Vec<models::IoRxtNgpcV1OnDemandNodePoolSpecCustomTaintsInner>**](io_rxt_ngpc_v1_OnDemandNodePool_spec_customTaints_inner.md)> | Custom taints to be applied to the nodes of SpotNodePool | [optional][readonly]
**desired** | **i32** | Number of Spot Servers required within the SpotNodePool. | 
**server_class** | **String** | ServerClass name for Spot Servers. Must be a valid name from available API: <a href=\"/rackspace-spot-public-api#getserverclass\" style=\"color: red;\">**ServerClasses**</a>.  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


