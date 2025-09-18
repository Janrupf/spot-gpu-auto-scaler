# \CloudspaceApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**create_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceApi.md#create_ngpc_rxt_io_v1_namespaced_cloud_space) | **POST** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces | Create cloudspace
[**delete_ngpc_rxt_io_v1_collection_namespaced_cloud_space**](CloudspaceApi.md#delete_ngpc_rxt_io_v1_collection_namespaced_cloud_space) | **DELETE** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces | Delete all cloudspaces
[**list_ngpc_rxt_io_v1_namespaced_cloud_space**](CloudspaceApi.md#list_ngpc_rxt_io_v1_namespaced_cloud_space) | **GET** /apis/ngpc.rxt.io/v1/namespaces/{namespace}/cloudspaces | Get all cloudspaces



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


## delete_ngpc_rxt_io_v1_collection_namespaced_cloud_space

> models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus delete_ngpc_rxt_io_v1_collection_namespaced_cloud_space(namespace)
Delete all cloudspaces

Delete CloudSpaces from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus**](io.k8s.apimachinery.pkg.apis.meta.v1.Status.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ngpc_rxt_io_v1_namespaced_cloud_space

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpaceList list_ngpc_rxt_io_v1_namespaced_cloud_space(namespace)
Get all cloudspaces

Retrieve all CloudSpaces from the specified namespace.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**namespace** | **String** | The namespace to which the Cloudspace belongs to. Desired namespace value can be obtained by calling api:  <a href=\"/rackspace-spot-public-api#helper-getorganizationslist\" style=\"color: red;\">**list of organizations**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodCloudSpaceList**](io.rxt.ngpc.v1.CloudSpaceList.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

