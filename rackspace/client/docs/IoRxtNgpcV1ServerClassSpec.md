# IoRxtNgpcV1ServerClassSpec

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**availability** | Option<**String**> | Availability describes the serverclass availability status For example, deprecated | [optional]
**category** | Option<**String**> | Category is a loose grouping of ServerClasses into different flavor types For example, general, compute, memory | [optional]
**display_name** | Option<**String**> | DisplayName specifies the human-readable name to use. If not set, the metadata.name should be used. | [optional]
**flavor_type** | Option<**String**> | FlavorType describes whether it is a VM or bare metal. This determines certain capabilities like nested virtualization | [optional]
**on_demand_pricing** | Option<[**models::IoRxtNgpcV1ServerClassSpecOnDemandPricing**](io_rxt_ngpc_v1_ServerClass_spec_onDemandPricing.md)> |  | [optional]
**provider** | [**models::IoRxtNgpcV1ServerClassSpecProvider**](io_rxt_ngpc_v1_ServerClass_spec_provider.md) |  | 
**region** | **String** | Region specifies the region where the servers belonging to this ServerClass resides in. | 
**resources** | Option<[**models::IoRxtNgpcV1ServerClassSpecResources**](io_rxt_ngpc_v1_ServerClass_spec_resources.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


