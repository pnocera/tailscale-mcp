//! Auto-generated handler for `/approve_user` endpoint.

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

/// Auto-generated parameters struct for `/approve_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ApproveUserParams {
#[schemars(description = r#"ID of the user."#)]
    pub user_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for ApproveUserParams {
    fn path() -> &'static str {
        "/users/{userId}/approve"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.user_id {
            params.insert("user_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/approve_user` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ApproveUserProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ApproveUserResponse(pub serde_json::Value);

impl IntoContents for ApproveUserResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ApproveUserResponse to Content")]
    }
}

/// `/users/{userId}/approve` endpoint handler
/// Approve a user
/// Approve a pending user's access to the tailnet. This is a no-op if user approval has not been enabled for the tailnet, or if the user is already approved. User approval can be managed using the &#91;tailnet settings endpoints&#93;(#tag/tailnetsettings). Learn more about &#91;user approval&#93;(/kb/1239/user-approval) and &#91;enabling user approval for your network&#93;(/kb/1239/user-approval#enable-user-approval-for-your-network). OAuth Scope: `users`. > ⓘ User-based access tokens cannot approve their own user.
#[doc = r#" - `user_id` (String, optional): ID of the user."#]
#[doc = r#"Verb: GET
Path: /users/{userId}/approve
Parameters: ApproveUserParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Users"#]
pub async fn approve_user_handler(
    config: &Config,
    params: &ApproveUserParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "approve_user",
        method = "GET",
        path = "/users/{userId}/approve",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "approve_user"
    );
    let resp = get_endpoint_response::<_, ApproveUserResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "approve_user",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "approve_user", error = ?e);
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
        let params = ApproveUserParams {
        user_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = ApproveUserProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
