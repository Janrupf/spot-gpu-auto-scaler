# IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_version** | Option<**String**> | ngpc.rxt.io/v1 | [optional]
**code** | Option<**i32**> | Suggested HTTP return code for this status, 0 if not set. | [optional]
**details** | Option<[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatusDetails**](io.k8s.apimachinery.pkg.apis.meta.v1.StatusDetails.md)> |  | [optional]
**kind** | Option<**String**> | Kind of kubernetes resource | [optional]
**message** | Option<**String**> | A human-readable description of the status of this operation. | [optional]
**metadata** | Option<[**models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodListMeta**](io.k8s.apimachinery.pkg.apis.meta.v1.ListMeta.md)> |  | [optional]
**reason** | Option<**String**> | A machine-readable description of why this operation is in the \"Failure\" status. If this value is empty there is no information available. A Reason clarifies an HTTP status code but does not override it. | [optional]
**status** | Option<**String**> | Status of the operation. One of: \"Success\" or \"Failure\". More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#spec-and-status | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


