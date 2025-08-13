//! Auto-generated handler for `/get_device_invite` endpoint.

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

/// Auto-generated parameters struct for `/get_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetDeviceInviteParams {
#[schemars(description = r#"ID of the device invite."#)]
    pub device_invite_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetDeviceInviteParams {
    fn path() -> &'static str {
        "/device-invites/{deviceInviteId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_invite_id {
            params.insert("device_invite_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetDeviceInviteProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetDeviceInviteResponse {
    #[schemars(description = r#" - `true` when the share invite has been accepted."#)]
    pub accepted: Option<bool>,
    #[schemars(description = r#" - The unique identifier for the invite. Supply this value wherever &#123;deviceInviteId&#125; is indicated in the endpoint."#)]
    pub id: Option<String>,
    #[schemars(description = r#" - The email to which the invite was sent. If empty, the invite was not emailed to anyone, but the inviteUrl can be shared manually."#)]
    pub email: Option<String>,
    #[schemars(description = r#" - Specifies whether the invited user is able to use the device as an exit node when the device is advertising as one."#)]
    pub allow_exit_node: Option<bool>,
    #[schemars(description = r#" - Specifies whether this device invite can be accepted more than once."#)]
    pub multi_use: Option<bool>,
    #[schemars(description = r#" - The ID of the user who created the share invite."#)]
    pub sharer_id: Option<f64>,
    #[schemars(description = r#" - The ID of the device being shared."#)]
    pub device_id: Option<f64>,
    #[schemars(description = r#" - The ID of the tailnet to which the shared device belongs."#)]
    pub tailnet_id: Option<f64>,
    #[schemars(description = r#" - The link to accept the invite. Anyone with this link can accept the invite. It is not restricted to the person to which the invite was emailed."#)]
    pub invite_url: Option<String>,
    #[schemars(description = r#" - The last time the invite was attempted to be sent to Email. Only ever set if `email` is not empty."#)]
    pub last_email_sent_at: Option<String>,
    #[schemars(description = r#" - Set when the invite has been accepted. It holds information about the user who accepted the share invite."#)]
    pub accepted_by: Option<serde_json::Value>,
    #[schemars(description = r#" - The creation time of the invite."#)]
    pub created: Option<String>,
}

impl IntoContents for GetDeviceInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetDeviceInviteResponse to Content")]
    }
}

/// `/device-invites/{deviceInviteId}` endpoint handler
/// Get a device invite
/// Retrieve a specific device invite. OAuth Scope: `device_invites:read`.
#[doc = r#" - `device_invite_id` (String, optional): ID of the device invite."#]
#[doc = r#"Verb: GET
Path: /device-invites/{deviceInviteId}
Parameters: GetDeviceInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: DeviceInvites"#]
pub async fn get_device_invite_handler(
    config: &Config,
    params: &GetDeviceInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_device_invite",
        method = "GET",
        path = "/device-invites/{deviceInviteId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_device_invite"
    );
    let resp = get_endpoint_response::<_, GetDeviceInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_device_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_device_invite", error = ?e);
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
        let params = GetDeviceInviteParams {
        device_invite_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetDeviceInviteProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
