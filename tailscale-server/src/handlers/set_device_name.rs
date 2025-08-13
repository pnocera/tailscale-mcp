//! Auto-generated handler for `/set_device_name` endpoint.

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

/// Auto-generated parameters struct for `/set_device_name` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetDeviceNameParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for SetDeviceNameParams {
    fn path() -> &'static str {
        "/device/{deviceId}/name"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/set_device_name` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetDeviceNameProperties {
#[schemars(description = r#" - The new name for the device. This can be provided as either the fully qualified domain name for the device (e.g. \"nodename.your-domain.ts.net\") or just the base name (e.g. \"nodename\"). If `name` is unset or provided empty, the device's name is reset to be generated from its OS hostname."#)]
    pub name: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct SetDeviceNameResponse(pub serde_json::Value);

impl IntoContents for SetDeviceNameResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize SetDeviceNameResponse to Content")]
    }
}

/// `/device/{deviceId}/name` endpoint handler
/// Set device name
/// When a device is added to a tailnet, its Tailscale &#91;device name&#93;(https://tailscale.com/kb/1098/machine-names) (also sometimes referred to as machine name) is generated from its OS hostname. The device name is the canonical name for the device on your tailnet. Device name changes immediately get propogated through your tailnet, so be aware that any existing &#91;Magic DNS&#93;(https://tailscale.com/kb/1081/magicdns) URLs using the old name will no longer work. OAuth Scope: `devices:core`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}/name
Parameters: SetDeviceNameParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn set_device_name_handler(
    config: &Config,
    params: &SetDeviceNameParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "set_device_name",
        method = "GET",
        path = "/device/{deviceId}/name",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "set_device_name"
    );
    let resp = get_endpoint_response::<_, SetDeviceNameResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "set_device_name",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "set_device_name", error = ?e);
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
        let params = SetDeviceNameParams {
        device_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = SetDeviceNameProperties {
        name: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
