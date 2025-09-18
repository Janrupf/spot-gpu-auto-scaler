# IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatusDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**causes** | Option<[**Vec<models::IoPeriodK8sPeriodApimachineryPeriodPkgPeriodApisPeriodMetaPeriodV1PeriodStatusCause>**](io.k8s.apimachinery.pkg.apis.meta.v1.StatusCause.md)> | The Causes array includes more details associated with the StatusReason failure. Not all StatusReasons may provide detailed causes. | [optional]
**group** | Option<**String**> | The group attribute of the resource associated with the status StatusReason. | [optional]
**kind** | Option<**String**> |  | [optional]
**name** | Option<**String**> | The name attribute of the resource associated with the status StatusReason (when there is a single name which can be described). | [optional]
**retry_after_seconds** | Option<**i32**> | If specified, the time in seconds before the operation should be retried. Some errors may indicate the client must take an alternate action - for those errors this field may indicate how long to wait before taking the alternate action. | [optional]
**uid** | Option<**String**> | UID of the resource. (when there is a single resource which can be described). More info: http://kubernetes.io/docs/user-guide/identifiers#uids | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


