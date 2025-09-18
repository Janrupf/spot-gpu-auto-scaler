# \KubeconfigGenerationApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**generate_kubeconfig**](KubeconfigGenerationApi.md#generate_kubeconfig) | **POST** /apis/auth.ngpc.rxt.io/v1/generate-kubeconfig | Generate kubeconfig (unauthenticated API)



## generate_kubeconfig

> models::GenerateKubeconfig200Response generate_kubeconfig(generate_kubeconfig_request)
Generate kubeconfig (unauthenticated API)

Generates a kubeconfig file for the specified organization and cloudspace using a refresh token. It is unauthenticated api, so doesn't require API token in headers when calling it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**generate_kubeconfig_request** | [**GenerateKubeconfigRequest**](GenerateKubeconfigRequest.md) |  | [required] |

### Return type

[**models::GenerateKubeconfig200Response**](generateKubeconfig_200_response.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

