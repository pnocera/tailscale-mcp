//! Auto-generated handler for `/delete_device` endpoint.

// Internal imports (std, crate)
use crate::common::*;
use crate::config::Config;

// External imports (alphabetized)
use agenterra_rmcp::handler::server::tool::IntoCallToolResult;
use agenterra_rmcp::model::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use utoipa::ToSchema;

/// Auto-generated parameters struct for `/delete_device` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    #[schemars(description = r#"Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#)]
    pub fields: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for DeleteDeviceParams {
    fn path() -> &'static str {
        "/device/{deviceId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.fields {
            params.insert("fields".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/delete_device` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceResponse(pub serde_json::Value);

impl IntoContents for DeleteDeviceResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize DeleteDeviceResponse to Content")]
    }
}

/// `/device/{deviceId}` endpoint handler
/// Delete a device
/// Deletes the device from its tailnet. The device must belong to the requesting user's tailnet. Deleting devices shared with the tailnet is not supported. OAuth Scope: `devices:core`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used. - `fields` (String, optional): Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}
Parameters: DeleteDeviceParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn delete_device_handler(
    config: &Config,
    params: &DeleteDeviceParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_device",
        method = "GET",
        path = "/device/{deviceId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "delete_device"
    );
    let resp = get_endpoint_response::<_, DeleteDeviceResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "delete_device",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_device", error = ?e);
        }
    }

    // Log outgoing API request as structured JSON
    resp.and_then(|r| r.into_call_tool_result())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;
    #[test]
    fn test_parameters_struct_serialization() {
        let params = DeleteDeviceParams {
        device_id: None,
            fields: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = DeleteDeviceProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
