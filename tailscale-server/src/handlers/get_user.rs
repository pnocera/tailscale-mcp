//! Auto-generated handler for `/get_user` endpoint.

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

/// Auto-generated parameters struct for `/get_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetUserParams {
#[schemars(description = r#"ID of the user."#)]
    pub user_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetUserParams {
    fn path() -> &'static str {
        "/users/{userId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_id {
            params.insert("user_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetUserProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetUserResponse {
    #[schemars(description = r#" - The profile pic URL for the user."#)]
    pub profile_pic_url: Option<String>,
    #[schemars(description = r#" - `true` when the user has a node currently connected to the control server."#)]
    pub currently_connected: Option<bool>,
    #[schemars(description = r#" - The name of the user."#)]
    pub display_name: Option<String>,
    #[schemars(description = r#" - The emailish login name of the user."#)]
    pub login_name: Option<String>,
    #[schemars(description = r#" - The role of the user. Learn more about &#91;user roles&#93;(kb/1138/user-roles)."#)]
    pub role: Option<String>,
    #[schemars(description = r#" - The status of the user."#)]
    pub status: Option<String>,
    #[schemars(description = r#" - The later of either: -The last time any of the user's nodes were connected to the network. -The last time the user authenticated to any tailscale service, including the admin panel."#)]
    pub last_seen: Option<String>,
    #[schemars(description = r#" - The unique identifier for the user. Supply this value wherever &#123;userId&#125; is indicated in an endpoint."#)]
    pub id: Option<String>,
    #[schemars(description = r#" - The tailnet that owns the user."#)]
    pub tailnet_id: Option<String>,
    #[schemars(description = r#" - The type of relation this user has to the tailnet associated with the request."#)]
    pub type_: Option<String>,
    #[schemars(description = r#" - The time the user joined their tailnet."#)]
    pub created: Option<String>,
    #[schemars(description = r#" - Number of devices the user owns."#)]
    pub device_count: Option<f64>,
}

impl IntoContents for GetUserResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetUserResponse to Content")]
    }
}

/// `/users/{userId}` endpoint handler
/// Get a user
/// Retrieve details about the specified user. OAuth Scope: `users:read`.
#[doc = r#" - `user_id` (String, optional): ID of the user."#]
#[doc = r#"Verb: GET
Path: /users/{userId}
Parameters: GetUserParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Users"#]
pub async fn get_user_handler(
    config: &Config,
    params: &GetUserParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_user",
        method = "GET",
        path = "/users/{userId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_user"
    );
    let resp = get_endpoint_response::<_, GetUserResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_user",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_user", error = ?e);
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
        let params = GetUserParams {
        user_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetUserProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
