//! Auto-generated handler for `/resend_user_invite` endpoint.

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

/// Auto-generated parameters struct for `/resend_user_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendUserInviteParams {
#[schemars(description = r#"ID of the user invite."#)]
    pub user_invite_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for ResendUserInviteParams {
    fn path() -> &'static str {
        "/user-invites/{userInviteId}/resend"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_invite_id {
            params.insert("user_invite_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/resend_user_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendUserInviteProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ResendUserInviteResponse(pub serde_json::Value);

impl IntoContents for ResendUserInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ResendUserInviteResponse to Content")]
    }
}

/// `/user-invites/{userInviteId}/resend` endpoint handler
/// Resend a user invite
/// Resend a user invite by email. You can only use this if the specified invite was originally created with an email specified. Refer to &#91;creating user invites for a tailnet&#93;(#tag/userinvites/post/tailnet/&#123;tailnet&#125;/user-invites). Note: Invite resends are rate limited to one per minute. > ⓘ Only permitted for user-owned keys, because invites require an inviting user.
#[doc = r#" - `user_invite_id` (String, optional): ID of the user invite."#]
#[doc = r#"Verb: GET
Path: /user-invites/{userInviteId}/resend
Parameters: ResendUserInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: UserInvites"#]
pub async fn resend_user_invite_handler(
    config: &Config,
    params: &ResendUserInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "resend_user_invite",
        method = "GET",
        path = "/user-invites/{userInviteId}/resend",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "resend_user_invite"
    );
    let resp = get_endpoint_response::<_, ResendUserInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "resend_user_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "resend_user_invite", error = ?e);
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
        let params = ResendUserInviteParams {
        user_invite_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = ResendUserInviteProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
