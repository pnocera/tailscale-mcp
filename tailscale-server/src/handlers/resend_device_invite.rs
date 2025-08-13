//! Auto-generated handler for `/resend_device_invite` endpoint.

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

/// Auto-generated parameters struct for `/resend_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendDeviceInviteParams {
#[schemars(description = r#"ID of the device invite."#)]
    pub device_invite_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for ResendDeviceInviteParams {
    fn path() -> &'static str {
        "/device-invites/{deviceInviteId}/resend"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_invite_id {
            params.insert("device_invite_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/resend_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendDeviceInviteProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ResendDeviceInviteResponse(pub serde_json::Value);

impl IntoContents for ResendDeviceInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ResendDeviceInviteResponse to Content")]
    }
}

/// `/device-invites/{deviceInviteId}/resend` endpoint handler
/// Resend a device invite
/// Resend a device invite by email. You can only use this if the specified invite was originally created with an email specified. Refer to &#91;creating device invites for a device&#93;(#tag/deviceinvites/post/device/&#123;deviceId&#125;/device-invites). Note: Invite resends are rate limited to one per minute. Note that device invites cannot be resent using an API access token generated from an OAuth client as the shared device is scoped to a user.
#[doc = r#" - `device_invite_id` (String, optional): ID of the device invite."#]
#[doc = r#"Verb: GET
Path: /device-invites/{deviceInviteId}/resend
Parameters: ResendDeviceInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: DeviceInvites"#]
pub async fn resend_device_invite_handler(
    config: &Config,
    params: &ResendDeviceInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "resend_device_invite",
        method = "GET",
        path = "/device-invites/{deviceInviteId}/resend",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "resend_device_invite"
    );
    let resp = get_endpoint_response::<_, ResendDeviceInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "resend_device_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "resend_device_invite", error = ?e);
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
        let params = ResendDeviceInviteParams {
        device_invite_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = ResendDeviceInviteProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
