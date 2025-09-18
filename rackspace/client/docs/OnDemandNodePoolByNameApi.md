# \OnDemandNodePoolByNameApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolByNameApi.md#create_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **POST** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools | Create ondemandnodepool
[**delete_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolByNameApi.md#delete_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **DELETE** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools/{name} | Delete ondemandnodepool by name
[**patch_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolByNameApi.md#patch_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **PATCH** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools/{name} | Edit ondemandnodepool by name
[**read_ngpc_rxt_io_v1_namespaced_on_demand_node_pool**](OnDemandNodePoolByNameApi.md#read_ngpc_rxt_io_v1_namespaced_on_demand_node_pool) | **GET** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/ondemandnodepools/{name} | Get ondemandnodepool by name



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


## delete_ngpc_rxt_io_v1_namespaced_on_demand_node_pool

> models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus delete_ngpc_rxt_io_v1_namespaced_on_demand_node_pool(name, namespace)
Delete ondemandnodepool by name

Delete an OnDemandNodePool by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | OnDemandNodePool name, must be a lowercase UUID | [required] |
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus**](io.k8s.apimachinery.pkg.apis.meta.v1.Status.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_ngpc_rxt_io_v1_namespaced_on_demand_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool patch_ngpc_rxt_io_v1_namespaced_on_demand_node_pool(name, namespace, body)
Edit ondemandnodepool by name

Update a OnDemandNodePool by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | OnDemandNodePool name, must be a lowercase UUID | [required] |
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |
**body** | **serde_json::Value** | This endpoint allows you to perform operations on the OnDemandNodePool configuration.   - `op`: Represents the operation to be performed.      - `add`: Adds a new field or value at the specified `path` in spec section of object.     - `replace`: Replaces the existing value at the specified `path` in spec section of object.   - `path`: Specifies the location within the object where the operation should be applied.     - For example, to add a new field, use **_/spec/newField**.     - To replace an existing field, use **_/spec/existingField**.   - `value`: Represents the data to be added or replaced at the specified path. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool**](io.rxt.ngpc.v1.OnDemandNodePool.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/apply-patch+yaml, application/json-patch+json, application/merge-patch+json
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## read_ngpc_rxt_io_v1_namespaced_on_demand_node_pool

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool read_ngpc_rxt_io_v1_namespaced_on_demand_node_pool(name, namespace)
Get ondemandnodepool by name

Retrieves the details of an OnDemandNodePool by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | OnDemandNodePool name, must be a lowercase UUID | [required] |
**namespace** | **String** | The namespace to which the OnDemandNodePool belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodOnDemandNodePool**](io.rxt.ngpc.v1.OnDemandNodePool.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

