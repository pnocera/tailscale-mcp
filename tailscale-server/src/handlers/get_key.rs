//! Auto-generated handler for `/get_key` endpoint.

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

/// Auto-generated parameters struct for `/get_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetKeyParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"The id of the key. The key ID can be found in the &#91;admin console&#93;(https://login.tailscale.com/admin/settings/keys)."#)]
    pub key_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetKeyParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/keys/{keyId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.key_id {
            params.insert("key_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetKeyProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetKeyResponse {
    #[schemars(description = r#" - The type of key. Can be one of \"auth\", \"client\" or \"api\". -\"auth\" refers to machine auth keys. -\"client\" refers to OAuth clients. -\"api\" refers to personal API access tokens or tokens generated using an OAuth client."#)]
    pub key_type: Option<String>,
    #[schemars(description = r#" - Response for a revoked (deleted) or expired key will have an `invalid` field set to true."#)]
    pub invalid: Option<bool>,
    #[schemars(description = r#" - The secret key material (only populated at creation time)."#)]
    pub key: Option<String>,
    #[schemars(description = r#" - "#)]
    pub id: Option<String>,
    #[schemars(description = r#" - A list of scopes granted to the key. Only applies to OAuth clients and API access tokens."#)]
    pub scopes: Option<Vec<String>>,
    #[schemars(description = r#" - ID of the user who created this key, empty for keys created by OAuth clients."#)]
    pub user_id: Option<String>,
    #[schemars(description = r#" - Duration in seconds until the key expires. Only applies to auth keys."#)]
    pub expiry_seconds: Option<f64>,
    #[schemars(description = r#" - "#)]
    pub description: Option<String>,
    #[schemars(description = r#" - `capabilities` is a mapping of resources to permissible actions."#)]
    pub capabilities: Option<serde_json::Value>,
    #[schemars(description = r#" - "#)]
    pub expires: Option<String>,
    #[schemars(description = r#" - "#)]
    pub created: Option<String>,
    #[schemars(description = r#" - A list of tags associated to the OAuth client. Auth keys created with this client must have these exact tags, or tags owned by the client's tags. Mandatory if the scopes include \"devices:core\" or \"auth_keys\". Only applies to OAuth clients."#)]
    pub tags: Option<Vec<String>>,
    #[schemars(description = r#" - "#)]
    pub revoked: Option<String>,
}

impl IntoContents for GetKeyResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetKeyResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/keys/{keyId}` endpoint handler
/// Get key
/// Returns a JSON object with information about a specific api access token, OAuth client or auth key, such as its creation and expiration dates and its capabilities. OAuth Scope: `api_access_tokens:read` grants access to personal API access tokens. OAuth Scope: `auth_keys:read` grants access to machine auth keys. OAuth Scope: `oauth_keys:read` grants access to OAuth clients and OAuth tokens.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `key_id` (String, optional): The id of the key. The key ID can be found in the &#91;admin console&#93;(https://login.tailscale.com/admin/settings/keys)."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/keys/{keyId}
Parameters: GetKeyParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Keys"#]
pub async fn get_key_handler(
    config: &Config,
    params: &GetKeyParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_key",
        method = "GET",
        path = "/tailnet/{tailnet}/keys/{keyId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_key"
    );
    let resp = get_endpoint_response::<_, GetKeyResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_key",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_key", error = ?e);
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
        let params = GetKeyParams {
        tailnet: None,
            key_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetKeyProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
