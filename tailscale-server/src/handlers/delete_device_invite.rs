//! Auto-generated handler for `/delete_device_invite` endpoint.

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

/// Auto-generated parameters struct for `/delete_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceInviteParams {
#[schemars(description = r#"ID of the device invite."#)]
    pub device_invite_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for DeleteDeviceInviteParams {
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

/// Auto-generated properties struct for `/delete_device_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceInviteProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteDeviceInviteResponse(pub serde_json::Value);

impl IntoContents for DeleteDeviceInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize DeleteDeviceInviteResponse to Content")]
    }
}

/// `/device-invites/{deviceInviteId}` endpoint handler
/// Delete a device invite
/// Delete a specific device invite. OAuth Scope: `device_invites`.
#[doc = r#" - `device_invite_id` (String, optional): ID of the device invite."#]
#[doc = r#"Verb: GET
Path: /device-invites/{deviceInviteId}
Parameters: DeleteDeviceInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: DeviceInvites"#]
pub async fn delete_device_invite_handler(
    config: &Config,
    params: &DeleteDeviceInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_device_invite",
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
        endpoint = "delete_device_invite"
    );
    let resp = get_endpoint_response::<_, DeleteDeviceInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "delete_device_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_device_invite", error = ?e);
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
        let params = DeleteDeviceInviteParams {
        device_invite_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = DeleteDeviceInviteProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
