//! Auto-generated handler for `/get_user_invite` endpoint.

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

/// Auto-generated parameters struct for `/get_user_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetUserInviteParams {
#[schemars(description = r#"ID of the user invite."#)]
    pub user_invite_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetUserInviteParams {
    fn path() -> &'static str {
        "/user-invites/{userInviteId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_invite_id {
            params.insert("user_invite_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_user_invite` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetUserInviteProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetUserInviteResponse {
    #[schemars(description = r#" - Included when `email` is not part of the tailnet's domain, or when `email` is empty. It is the link to accept the invite. When included, anyone with this link can accept the invite. It is not restricted to the person to which the invite was emailed. When `email` is part of the tailnet's domain (has the same @domain.com suffix as the tailnet), the user can join the tailnet automatically by logging in with their domain email at https://login.tailscale.com/start. They'll be assigned the specified `role` upon signing in for the first time."#)]
    pub invite_url: Option<String>,
    #[schemars(description = r#" - The unique identifier for the invite. Supply this value wherever `userInviteId` is indicated in the endpoint."#)]
    pub id: Option<String>,
    #[schemars(description = r#" - The tailnet user role to assign to the invited user upon accepting the invite."#)]
    pub role: Option<String>,
    #[schemars(description = r#" - The ID of the tailnet to which the user was invited."#)]
    pub tailnet_id: Option<f64>,
    #[schemars(description = r#" - The ID of the user who created the invite."#)]
    pub inviter_id: Option<f64>,
    #[schemars(description = r#" - The last time the invite was attempted to be sent to Email. Only ever set if `email` is not empty."#)]
    pub last_email_sent_at: Option<String>,
    #[schemars(description = r#" - The email to which the invite was sent. If empty, the invite was not emailed to anyone, but the inviteUrl can be shared manually."#)]
    pub email: Option<String>,
}

impl IntoContents for GetUserInviteResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetUserInviteResponse to Content")]
    }
}

/// `/user-invites/{userInviteId}` endpoint handler
/// Get a user invite
/// Retrieve a specific user invite.
#[doc = r#" - `user_invite_id` (String, optional): ID of the user invite."#]
#[doc = r#"Verb: GET
Path: /user-invites/{userInviteId}
Parameters: GetUserInviteParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: UserInvites"#]
pub async fn get_user_invite_handler(
    config: &Config,
    params: &GetUserInviteParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_user_invite",
        method = "GET",
        path = "/user-invites/{userInviteId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_user_invite"
    );
    let resp = get_endpoint_response::<_, GetUserInviteResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_user_invite",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_user_invite", error = ?e);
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
        let params = GetUserInviteParams {
        user_invite_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetUserInviteProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
