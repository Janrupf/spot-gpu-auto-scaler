# \OnDemandNodePoolApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolApi.md#create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **POST** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools | Create ondemandnodepool
[**delete_ngpc_rxt_io_v1_collection_namespaced_on_demand_node_pool**](OnDemandNodePoolApi.md#delete_ngpc_rxt_io_v1_collection_namespaced_on_demand_node_pool) | **DELETE** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools | Delete all ondemandnodepools
[**list_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolApi.md#list_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **GET** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools | Get all ondemandnodepools



## create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool(namespace, body)
Create ondemandnodepool

Create an OnDemandNodePool in the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |
**body** | [**IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool**](IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool.md) | - Use value for `apiVersion` as `ngpc.rxt.io/v1`. - Use value for `kind` as `OnDemandNodePool`. - In the `metadata` object:   - Enter a value for the `name` field in the `metadata` object to name your OnDemandNodePool.     The name must be a `lowercase UUID` only.    - Select the `namespace` in which the OnDemandNodePool should be created.      This should match the `namespace` used in the path parameter above.    - `creationTimestamp` and `deletionTimestamp`: Represents timestamp for SpotNodePool creation. Leave it as default only.  - In the `spec` object:   - `cloudSpace`: Specify the name of your cloudspace in which SpotNodePool should be created.    - `desired`: The desired number of resources (nodes) to be provisioned.   - `serverClass`: Specify the Serverclass type for the cloudspace. Refer to Serverclass api for available serverclasses. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool**](io.rxt.ngpc.v1.OnDemandNodePool.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/json, application/yaml
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ngpc_rxt_io_v1_collection_namespaced_on_demand_node_pool

> models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus delete_ngpc_rxt_io_v1_collection_namespaced_on_demand_node_pool(namespace)
Delete all ondemandnodepools

Delete all OnDenamdNodePools from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus**](io.k8s.apimachinery.pkg.apis.meta.v1.Status.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ngpc_rxt_io_v1_namespaced_on_demand_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePoolList list_ngpc_rxt_io_v1_namespaced_on_demand_node_pool(namespace)
Get all ondemandnodepools

Retrieve all OnDemandNodePools from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePoolList**](io.rxt.ngpc.v1.OnDemandNodePoolList.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

