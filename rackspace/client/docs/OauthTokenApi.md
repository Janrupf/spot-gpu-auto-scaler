# \OauthTokenApi

All URIs are relative to *https://spot.rackspace.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**getoauthtoken**](OauthTokenApi.md#getoauthtoken) | **POST** /oauth/token | Get OAuth token (unauthenticated api)



## getoauthtoken

> models::Getoauthtoken200Response getoauthtoken(content_type, client_id, grant_type, refresh_token)
Get OAuth token (unauthenticated api)

Retrieve an OAuth Access token for specified a refresh token. Take `id_token` value from **response** as Oauth access token value for all subsequent authorization API calls.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**content_type** | **String** | Must be set to `application/x-www-form-urlencoded` for the request to be processed correctly. | [required] |[default to application/x-www-form-urlencoded]
**client_id** | Option<**String**> | Use `mwG3lUMV8KyeMqHe4fJ5Bb3nM1vBvRNa` as client_id in request parameter when requesting for access token. |  |[default to mwG3lUMV8KyeMqHe4fJ5Bb3nM1vBvRNa]
**grant_type** | Option<**String**> | The type of grant needed. Use the literal string `refresh_token` as its value to obtain a new access token in response. |  |[default to refresh_token]
**refresh_token** | Option<**String**> | Obtain a Refresh Token from the API: <a href=\\\"https://spot.rackspace.com/ui/api-access/terraform\\\" style=\\\"color: red;\\\">Rackspace Spot Console</a>. and use it here as request parameter.  Steps:  - Log in to the Rackspace Spot Console.   - In the dashboard's sidebar, navigate to API Access > Terraform.   - Click Get New Token to generate a refresh token.   - Use the refresh token obtained as a parameter in your request. |  |[default to <Enter_refresh_token_here>]

### Return type

[**models::Getoauthtoken200Response**](getoauthtoken_200_response.md)

### Authorization

[BearerToken](../README.md#BearerToken)

### HTTP request headers

- **Content-Type**: application/x-www-form-urlencoded
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

