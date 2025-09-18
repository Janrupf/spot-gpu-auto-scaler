# \RegionByNameApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**read_ngpc_rxt_io_v1_region**](RegionByNameApi.md#read_ngpc_rxt_io_v1_region) | **GET** /apis/ngpc.rxt.io/v1/regions/{name} | Get region by name



## read_ngpc_rxt_io_v1_region

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodRegion read_ngpc_rxt_io_v1_region(name)
Get region by name

Get the specified Region.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Use a valid Region name. Some available regions are:   - us-central-dfw-2   - us-east-iad-1   - eu-west-lon-1   - uk-lon-1   - us-west-sjc-1   - us-central-ord-1   - us-central-dfw-1  To get more information on available regions, refer to the regions endpoint:   <a href=\"/rackspace-spot-public-api#getregion\" style=\"color: red;\">**Regions**</a>. | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodRegion**](io.rxt.ngpc.v1.Region.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

