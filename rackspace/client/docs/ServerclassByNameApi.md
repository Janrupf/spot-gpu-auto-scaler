# \ServerclassByNameApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**read_ngpc_rxt_io_v1_server_class**](ServerclassByNameApi.md#read_ngpc_rxt_io_v1_server_class) | **GET** /apis/ngpc.rxt.io/v1/serverclasses/{name} | Get serverclass by name



## read_ngpc_rxt_io_v1_server_class

> models::IoPeriodRxtPeriodNgpcPeriodV1PeriodServerClass read_ngpc_rxt_io_v1_server_class(name)
Get serverclass by name

Read the specified ServerClass

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | Use a valid Serverclass name. Some available serverclasses are:   - gp.vs1.medium-dfw   - gp.vs1.small-dfw   - mh.vs1.large-dfw   - mh.vs1.xlarge-dfw   - ch.vs1.medium-dfw   - gp.bm2.large-dfw   - mh.vs1.medium-dfw   - gp.bm2.medium-dfw   - mh.vs1.2xlarge-dfw   - mh.vs1.2xlarge-iad   - gp.vs1.2xlarge-lon   - gp.vs1.xlarge-lon   - ch.vs1.xlarge-iad   - gp.bm2.medium-lon   - ch.vs1.medium-iad   - gp.bm2.small-lon   - ch.vs1.2xlarge-iad   - mh.vs1.xlarge-iad   - mh.vs1.large-iad   - ch.vs1.large-lon   - gp.bm2.large-lon   - mh.vs1.2xlarge-lon   - ch.vs1.large-iad   - gp.bm2.small-iad   - ch.vs1.2xlarge-lon   - ch.vs1.medium-lon   - mh.vs1.medium-lon   - mh.vs1.large-lon   - mh.vs1.xlarge-lon   - gp.vs1.small-iad   - ch.vs1.xlarge-lon   - io.bm2-lon   - io.bm2-iad   - gp.vs1.large-lon   - ch.vs1.2xlarge-dfw   - ch.vs1.xlarge-dfw   - gp.vs1.2xlarge-iad   - mh.vs1.medium-iad   - gp.vs1.large-iad   - gp.vs1.large-dfw   - ch.vs1.large-dfw   - gp.vs1.medium-lon   - gp.vs1.xlarge-dfw   - gp.vs1.medium-iad   - gp.vs1.xlarge-iad   To get more information on available serverclasses, refer to the serverclasses endpoint: <a href=\"/rackspace-spot-public-api#getserverclass\" style=\"color: red;\">**ServerClasses**</a>.  | [required] |

### Return type

[**models::IoPeriodRxtPeriodNgpcPeriodV1PeriodServerClass**](io.rxt.ngpc.v1.ServerClass.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/yaml

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

