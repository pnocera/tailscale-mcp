//! Auto-generated handler for `/set_device_ip` endpoint.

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

/// Auto-generated parameters struct for `/set_device_ip` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetDeviceIpParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for SetDeviceIpParams {
    fn path() -> &'static str {
        "/device/{deviceId}/ip"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/set_device_ip` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetDeviceIpProperties {
#[schemars(description = r#" - The new IPv4 address for the device."#)]
    pub ipv4: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct SetDeviceIpResponse(pub serde_json::Value);

impl IntoContents for SetDeviceIpResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize SetDeviceIpResponse to Content")]
    }
}

/// `/device/{deviceId}/ip` endpoint handler
/// Set device IPv4 address
/// When a device is added to a tailnet, its Tailscale IPv4 address is set at random either from the CGNAT range, or a subset of the CGNAT range specified by an &#91;ip pool&#93;(https://tailscale.com/kb/1304/ip-pool). This endpoint can be used to replace the existing IPv4 address with a specific value. This action will break any existing connections to this machine. You will need to reconnect to this machine using the new IP address. You may also need to flush your DNS cache. OAuth Scope: `devices:core`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}/ip
Parameters: SetDeviceIpParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn set_device_ip_handler(
    config: &Config,
    params: &SetDeviceIpParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "set_device_ip",
        method = "GET",
        path = "/device/{deviceId}/ip",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "set_device_ip"
    );
    let resp = get_endpoint_response::<_, SetDeviceIpResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "set_device_ip",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "set_device_ip", error = ?e);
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
        let params = SetDeviceIpParams {
        device_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = SetDeviceIpProperties {
        ipv4: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
