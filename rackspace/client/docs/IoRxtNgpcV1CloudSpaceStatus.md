# IoRxtNgpcV1CloudSpaceStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_server_endpoint** | Option<**String**> |  | [optional]
**assigned_servers** | Option<[**std::collections::HashMap<String, models::IoRxtNgpcV1CloudSpaceStatusAssignedServersValue>**](io_rxt_ngpc_v1_CloudSpace_status_assignedServers_value.md)> | ServerStatus contains status of servers configuring | [optional]
**bids** | Option<[**std::collections::HashMap<String, models::IoRxtNgpcV1CloudSpaceStatusBidsValue>**](io_rxt_ngpc_v1_CloudSpace_status_bids_value.md)> | Map of each bid and it's WonCount status | [optional]
**cloudspace_class_name** | Option<**String**> | CloudspaceClass that this cloudspace uses, valid only if deploymentType=gen2. Will be assigned by Cloudspace controller during cloudspace creation | [optional]
**cluster_ref** | Option<[**models::IoRxtNgpcV1CloudSpaceStatusClusterRef**](io_rxt_ngpc_v1_CloudSpace_status_clusterRef.md)> |  | [optional]
**conditions** | Option<[**Vec<models::IoRxtNgpcV1CloudSpaceStatusConditionsInner>**](io_rxt_ngpc_v1_CloudSpace_status_conditions_inner.md)> | Conditions defines current service state of the CloudSpace. | [optional]
**current_kubernetes_version** | Option<**String**> | CurrentKubernetesVersion contains the current version of Kubernetes running in the CloudSpace | [optional]
**first_ready_timestamp** | Option<**String**> | Contains the time at which the cloudspace first moved to Ready phase | [optional]
**health** | Option<**String**> | Health indicates if CloudSpace has a working APIServer and available nodes | [optional]
**pending_allocations** | Option<[**std::collections::HashMap<String, models::IoRxtNgpcV1CloudSpaceStatusPendingAllocationsValue>**](io_rxt_ngpc_v1_CloudSpace_status_pendingAllocations_value.md)> | Outstanding pooler Allocation IDs for Cloud Instances | [optional]
**phase** | Option<**String**> | Phase indicates the current state of the Cloud. | [optional]
**reason** | Option<**String**> | Reason contains the reason why the CloudSpace is in a certain phase. | [optional]
**ssh_secret_name** | Option<**String**> | SSHSecretName contains the SSH Key Secret to access nodes in the CloudSpace | [optional]
**upgrade_phase** | Option<**String**> | UpgradePhase indicates the current state of the CloudSpace upgrade | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


