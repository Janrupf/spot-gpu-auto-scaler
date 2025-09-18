# \CloudspaceByNameApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceByNameApi.md#create_ngpc_rxt_io_v1_namespaced_cloud_space) | **POST** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces | Create cloudspace
[**delete_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceByNameApi.md#delete_ngpc_rxt_io_v1_namespaced_cloud_space) | **DELETE** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces/{name} | Delete cloudspace by name
[**patch_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceByNameApi.md#patch_ngpc_rxt_io_v1_namespaced_cloud_space) | **PATCH** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces/{name} | Edit cloudspace by name
[**read_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceByNameApi.md#read_ngpc_rxt_io_v1_namespaced_cloud_space) | **GET** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces/{name} | Get cloudspace by name



## create_ngpc_rxt_io_v1_namespaced_cloud_space

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace create_ngpc_rxt_io_v1_namespaced_cloud_space(namespace, body)
Create cloudspace

Create a CloudSpace in the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |
**body** | [**IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace**](IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace.md) | - Use value for `apiVersion` as `ngpc.rxt.io/v1`. - Use value for `kind` as `CloudSpace`. - In the `metadata` object:   - Enter a value for the `name` field to name your CloudSpace.    - Select the `namespace` in which the CloudSpace should be created.      This should match the `namespace` used in the path parameter above.    - `creationTimestamp` and `deletionTimestamp`: Represents timestamp for cloudspace creation. Leave it as default only.  - In the `spec` object:    - Provide the `region` from the list returned by the Regions API.    - Enter the `webhook` URL (Slack channel webhook) to receive node preemption event notifications.    - Choose the `kubernetesVersion` for your CloudSpace.     Currently available versions are:     - **1.31.1(latest)**     - **1.30.10**     - **1.29.6**    - You can leave `cloud`, `cni`, and `HAControlPlane` fields as default unless custom values are needed. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace**](io.rxt.ngpc.v1.CloudSpace.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/json, application/yaml
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_ngpc_rxt_io_v1_namespaced_cloud_space

> models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus delete_ngpc_rxt_io_v1_namespaced_cloud_space(name, namespace)
Delete cloudspace by name

Delete a CloudSpace by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | name of the CloudSpace | [required] |
**namespace** | **String** | TThe namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus**](io.k8s.apimachinery.pkg.apis.meta.v1.Status.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## patch_ngpc_rxt_io_v1_namespaced_cloud_space

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace patch_ngpc_rxt_io_v1_namespaced_cloud_space(name, namespace, body)
Edit cloudspace by name

Update a CloudSpace by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | name of the CloudSpace | [required] |
**namespace** | **String** | The namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |
**body** | **serde_json::Value** | This endpoint allows you to perform operations on the cloudspace configuration.   - `op`: Represents the operation to be performed.      - `add`: Adds a new field or value at the specified `path` in spec section of object.     - `replace`: Replaces the existing value at the specified `path` in spec section of object.   - `path`: Specifies the location within the object where the operation should be applied.     - For example, to add a new field, use **_/spec/newField**.     - To replace an existing field, use **_/spec/existingField**.   - `value`: Represents the data to be added or replaced at the specified path. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace**](io.rxt.ngpc.v1.CloudSpace.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/apply-patch+yaml, application/json-patch+json, application/merge-patch+json
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## read_ngpc_rxt_io_v1_namespaced_cloud_space

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace read_ngpc_rxt_io_v1_namespaced_cloud_space(name, namespace)
Get cloudspace by name

Retrieves the details of a CloudSpace by its name from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | CloudSpace Name | [required] |
**namespace** | **String** | The namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpace**](io.rxt.ngpc.v1.CloudSpace.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

