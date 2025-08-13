//! Auto-generated handler for `/accept_device_invite` endpoint.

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

/// Auto-generated parameters struct for `/accept_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct AcceptDeviceInviteParams {
}

// Implement Endpoint for generic handler
impl Endpoint for AcceptDeviceInviteParams {
    fn path() -> &'static str {
        "/device-invites/-/accept"
    }

    fn get_params(&self) -> HashMap<String, String> {
        HashMap::new()
    }
}

/// Auto-generated properties struct for `/accept_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct AcceptDeviceInviteProperties {
#[schemars(description = r#" - The URL of the invite (in the form `https://login.tailscale.com/admin/invite/&#123;code&#125;`) or the `&#123;code&#125;` component of the URL."#)]
    pub invite: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct AcceptDeviceInviteResponse {
    #[schemars(description = r#" - The user accepting the device share invite."#)]
    pub accepted_by: Option<serde_json::Value>,
    #[schemars(description = r#" - Information about the device being shared."#)]
    pub device: Option<serde_json::Value>,
    #[schemars(description = r#" - The user who create the device share invite."#)]
    pub sharer: Option<serde_json::Value>,
}

impl IntoContents for AcceptDeviceInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize AcceptDeviceInviteResponse to Content")]
    }
}

/// `/device-invites/-/accept` endpoint handler
/// Accept a device invite
/// Accepts the invitation to share a device into the requesting user's tailnet. Note that device invites cannot be accepted using an API access token generated from an OAuth client as the shared device is scoped to a user.
#[doc = r#"Verb: GET
Path: /device-invites/-/accept
Parameters: AcceptDeviceInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: DeviceInvites"#]
pub async fn accept_device_invite_handler(
    config: &Config,
    params: &AcceptDeviceInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "accept_device_invite",
        method = "GET",
        path = "/device-invites/-/accept",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "accept_device_invite"
    );
    let resp = get_endpoint_response::<_, AcceptDeviceInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "accept_device_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "accept_device_invite", error = ?e);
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
        let params = AcceptDeviceInviteParams {
        };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = AcceptDeviceInviteProperties {
        invite: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
