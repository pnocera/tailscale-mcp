//! Auto-generated handler for `/create_device_invites` endpoint.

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

/// Auto-generated parameters struct for `/create_device_invites` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateDeviceInvitesParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for CreateDeviceInvitesParams {
    fn path() -> &'static str {
        "/device/{deviceId}/device-invites"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/create_device_invites` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateDeviceInvitesProperties {
#[schemars(description = r#" - Whether the invite can be accepted more than once. When set to `true`, it results in an invite that can be accepted up to 1,000 times."#)]
    pub multi_use: Option<bool>,
    #[schemars(description = r#" - Whether the invited user can use the device as an exit node when it advertises as one."#)]
    pub allow_exit_node: Option<bool>,
    #[schemars(description = r#" - The email to send the created invite to. If not set, the endpoint generates and returns an invite URL (but doesn't send it out)."#)]
    pub email: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct CreateDeviceInvitesResponse(pub Vec<serde_json::Value>);

impl IntoContents for CreateDeviceInvitesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize CreateDeviceInvitesResponse to Content")]
    }
}

/// `/device/{deviceId}/device-invites` endpoint handler
/// Create device invites
/// Create new share invites for a device. Note that device invites cannot be created using an API access token generated from an OAuth client as the shared device is scoped to a user.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}/device-invites
Parameters: CreateDeviceInvitesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: DeviceInvites"#]
pub async fn create_device_invites_handler(
    config: &Config,
    params: &CreateDeviceInvitesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "create_device_invites",
        method = "GET",
        path = "/device/{deviceId}/device-invites",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "create_device_invites"
    );
    let resp = get_endpoint_response::<_, CreateDeviceInvitesResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "create_device_invites",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "create_device_invites", error = ?e);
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
        let params = CreateDeviceInvitesParams {
        device_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = CreateDeviceInvitesProperties {
        multi_use: None,
            allow_exit_node: None,
            email: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
