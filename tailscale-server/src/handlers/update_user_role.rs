//! Auto-generated handler for `/update_user_role` endpoint.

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

/// Auto-generated parameters struct for `/update_user_role` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateUserRoleParams {
#[schemars(description = r#"ID of the user."#)]
    pub user_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for UpdateUserRoleParams {
    fn path() -> &'static str {
        "/users/{userId}/role"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_id {
            params.insert("user_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/update_user_role` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateUserRoleProperties {
#[schemars(description = r#" - The role of the user. Learn more about &#91;user roles&#93;(kb/1138/user-roles)."#)]
    pub role: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateUserRoleResponse(pub serde_json::Value);

impl IntoContents for UpdateUserRoleResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpdateUserRoleResponse to Content")]
    }
}

/// `/users/{userId}/role` endpoint handler
/// Update user role
/// Update the role for the specified user. Learn more about &#91;user roles&#93;(kb/1138/user-roles). OAuth Scope: `users`. > ⓘ User-based access tokens cannot update their own user's role.
#[doc = r#" - `user_id` (String, optional): ID of the user."#]
#[doc = r#"Verb: GET
Path: /users/{userId}/role
Parameters: UpdateUserRoleParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Users"#]
pub async fn update_user_role_handler(
    config: &Config,
    params: &UpdateUserRoleParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_user_role",
        method = "GET",
        path = "/users/{userId}/role",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "update_user_role"
    );
    let resp = get_endpoint_response::<_, UpdateUserRoleResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "update_user_role",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_user_role", error = ?e);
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
        let params = UpdateUserRoleParams {
        user_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = UpdateUserRoleProperties {
        role: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
