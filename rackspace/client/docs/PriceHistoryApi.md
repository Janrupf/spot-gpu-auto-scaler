# \PriceHistoryApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**history_server_class_get**](PriceHistoryApi.md#history_server_class_get) | **GET** /history/{server_class} | Get price history for a server class (unauthenticated api)



## history_server_class_get

> models::HistoryServerClassGet200Response history_server_class_get(server_class)
Get price history for a server class (unauthenticated api)

Retrieve historical price data for a given server class. This api does not require bearerToken for its usage.  Valid `server_class` values include: - gp.vs1.medium-dfw - gp.vs1.small-dfw - mh.vs1.large-dfw - mh.vs1.xlarge-dfw - ch.vs1.medium-dfw - gp.bm2.large-dfw - mh.vs1.medium-dfw - gp.bm2.medium-dfw - mh.vs1.2xlarge-dfw - mh.vs1.2xlarge-iad - gp.vs1.2xlarge-lon - gp.vs1.xlarge-lon - ch.vs1.xlarge-iad - gp.bm2.medium-lon - ch.vs1.medium-iad - gp.bm2.small-lon - ch.vs1.2xlarge-iad - mh.vs1.xlarge-iad - mh.vs1.large-iad - ch.vs1.large-lon - gp.bm2.large-lon - mh.vs1.2xlarge-lon - ch.vs1.large-iad - gp.bm2.small-iad - ch.vs1.2xlarge-lon - ch.vs1.medium-lon - mh.vs1.medium-lon - mh.vs1.large-lon - mh.vs1.xlarge-lon - gp.vs1.small-iad - ch.vs1.xlarge-lon - io.bm2-lon - io.bm2-iad - gp.vs1.large-lon - ch.vs1.2xlarge-dfw - ch.vs1.xlarge-dfw - gp.vs1.2xlarge-iad - mh.vs1.medium-iad - gp.vs1.large-iad - gp.vs1.large-dfw - ch.vs1.large-dfw - gp.vs1.medium-lon - gp.vs1.xlarge-dfw - gp.vs1.medium-iad - gp.vs1.xlarge-iad 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**server_class** | **String** | Server class name (e.g., `gp.vs1.medium-dfw`). Must be a valid name from available API: <a href=\"/rackspace-spot-public-api#getserverclass\" style=\"color: red;\">**ServerClasses**</a>. | [required] |

### Return type

[**models::HistoryServerClassGet200Response**](_history__server_class__get_200_response.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

