//! Auto-generated handler for `/delete_user` endpoint.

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

/// Auto-generated parameters struct for `/delete_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteUserParams {
#[schemars(description = r#"ID of the user."#)]
    pub user_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for DeleteUserParams {
    fn path() -> &'static str {
        "/users/{userId}/delete"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_id {
            params.insert("user_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/delete_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct DeleteUserProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct DeleteUserResponse(pub serde_json::Value);

impl IntoContents for DeleteUserResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize DeleteUserResponse to Content")]
    }
}

/// `/users/{userId}/delete` endpoint handler
/// Delete a user
/// > ⓘ This endpoint is available for the &#91;Personal and Enterprise plans&#93;(/pricing). Delete a user from their tailnet. Learn more about &#91;deleting users&#93;(/kb/1145/remove-team-members#deleting-users). OAuth Scope: `users`. > ⓘ User-based access tokens cannot delete their own user.
#[doc = r#" - `user_id` (String, optional): ID of the user."#]
#[doc = r#"Verb: GET
Path: /users/{userId}/delete
Parameters: DeleteUserParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Users"#]
pub async fn delete_user_handler(
    config: &Config,
    params: &DeleteUserParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "delete_user",
        method = "GET",
        path = "/users/{userId}/delete",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "delete_user"
    );
    let resp = get_endpoint_response::<_, DeleteUserResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "delete_user",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "delete_user", error = ?e);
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
        let params = DeleteUserParams {
        user_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = DeleteUserProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
