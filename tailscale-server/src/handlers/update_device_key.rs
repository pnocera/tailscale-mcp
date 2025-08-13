//! Auto-generated handler for `/update_device_key` endpoint.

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

/// Auto-generated parameters struct for `/update_device_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateDeviceKeyParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for UpdateDeviceKeyParams {
    fn path() -> &'static str {
        "/device/{deviceId}/key"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/update_device_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateDeviceKeyProperties {
#[schemars(description = r#" - -If `true`, disable the device's key expiry. The original key expiry time is still maintained. Upon re-enabling, the key will expire at that original time. -If `false`, enable the device's key expiry. Sets the key to expire at the original expiry time prior to disabling. The key may already have expired. In that case, the device must be re-authenticated."#)]
    pub key_expiry_disabled: Option<bool>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateDeviceKeyResponse(pub serde_json::Value);

impl IntoContents for UpdateDeviceKeyResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpdateDeviceKeyResponse to Content")]
    }
}

/// `/device/{deviceId}/key` endpoint handler
/// Update device key
/// When a device is added to a tailnet, its key expiry is set according to the tailnet's key expiry setting. If the key is not refreshed and expires, the device can no longer communicate with other devices in the tailnet. OAuth Scope: `devices:core`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}/key
Parameters: UpdateDeviceKeyParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn update_device_key_handler(
    config: &Config,
    params: &UpdateDeviceKeyParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_device_key",
        method = "GET",
        path = "/device/{deviceId}/key",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "update_device_key"
    );
    let resp = get_endpoint_response::<_, UpdateDeviceKeyResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "update_device_key",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_device_key", error = ?e);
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
        let params = UpdateDeviceKeyParams {
        device_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = UpdateDeviceKeyProperties {
        key_expiry_disabled: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
