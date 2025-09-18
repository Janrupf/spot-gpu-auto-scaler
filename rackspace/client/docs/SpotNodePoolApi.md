# \SpotNodePoolApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ngpc_rxt_io_v1_namespaced_spot_node_pool**](SpotNodePoolApi.md#create_ngpc_rxt_io_v1_namespaced_spot_node_pool) | **POST** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/spotnodepools | Create spotnodepool
[**delete_ngpc_rxt_io_v1_collection_namespaced_spot_node_pool**](SpotNodePoolApi.md#delete_ngpc_rxt_io_v1_collection_namespaced_spot_node_pool) | **DELETE** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/spotnodepools | Delete all spotnodepools
[**list_ngpc_rxt_io_v1_namespaced_spot_node_pool**](SpotNodePoolApi.md#list_ngpc_rxt_io_v1_namespaced_spot_node_pool) | **GET** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/spotnodepools | Get all spotnodepools



## create_ngpc_rxt_io_v1_namespaced_spot_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool create_ngpc_rxt_io_v1_namespaced_spot_node_pool(namespace, body)
Create spotnodepool

Create a SpotNodePool in the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the SpotNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |
**body** | [**IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool**](IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool.md) | - Use value for `apiVersion` as `ngpc.rxt.io/v1`. - Use value for `kind` as `SpotNodePool`. - In the `metadata` object:   - Enter a value for the `name` field in the `metadata` object to name your SpotNodePool.     The name must be a `lowercase UUID` only.    - Select the `namespace` in which the SpotNodePool should be created.      This should match the `namespace` used in the path parameter above.    - `creationTimestamp` and `deletionTimestamp`: Represents timestamp for SpotNodePool creation. Leave it as default only.  - In the `spec` object:    - `autoscaling`: Configure autoscaling settings.      - `enabled`: Set whether autoscaling is enabled. (e.g., true or false)      - `maxNodes`: The maximum number of nodes allowed when autoscaling is enabled.     - `minNodes`: The minimum number of nodes required when autoscaling is enabled.    - `bidPrice`: Define the bid price to bid for the spot servers (instances).   - `cloudSpace`: Specify the name of your cloudspace in which SpotNodePool should be created.   - `desired`: The desired number of resources (nodes) to be provisioned.   - `serverClass`: Specify the Serverclass type for the cloudspace. Refer to Serverclass api for available serverclasses. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePool**](io.rxt.ngpc.v1.SpotNodePool.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/json, application/yaml
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ngpc_rxt_io_v1_collection_namespaced_spot_node_pool

> models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus delete_ngpc_rxt_io_v1_collection_namespaced_spot_node_pool(namespace)
Delete all spotnodepools

Delete all SpotNodePools from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the SpotNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus**](io.k8s.apimachinery.pkg.apis.meta.v1.Status.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ngpc_rxt_io_v1_namespaced_spot_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePoolList list_ngpc_rxt_io_v1_namespaced_spot_node_pool(namespace)
Get all spotnodepools

Retrieve all SpotNodePools from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the SpotNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodSpotNodePoolList**](io.rxt.ngpc.v1.SpotNodePoolList.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

