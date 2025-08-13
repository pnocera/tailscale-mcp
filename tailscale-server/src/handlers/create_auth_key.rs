//! Auto-generated handler for `/create_auth_key` endpoint.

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

/// Auto-generated parameters struct for `/create_auth_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateAuthKeyParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for CreateAuthKeyParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/keys"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/create_auth_key` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateAuthKeyProperties {
#[schemars(description = r#" - A list of tags associated to the OAuth client. Auth keys created with this client must have these exact tags, or tags owned by the client's tags. Mandatory if the scopes include \"devices:core\" or \"auth_keys\". Only applies to OAuth clients."#)]
    pub tags: Option<Vec<String>>,
    #[schemars(description = r#" - Specifies the duration in seconds until the key expires. Defaults to 90 days if not supplied. Only applies to auth keys."#)]
    pub expiry_seconds: Option<f64>,
    #[schemars(description = r#" - The type of key to create. Must be either \"auth\" or \"client\". Defaults to \"auth\" if omitted."#)]
    pub key_type: Option<String>,
    #[schemars(description = r#" - A short string specifying the purpose of the key. Can be a maximum of 50 alphanumeric characters. Hyphens and spaces are also allowed."#)]
    pub description: Option<String>,
    #[schemars(description = r#" - `capabilities` is a mapping of resources to permissible actions."#)]
    pub capabilities: Option<serde_json::Value>,
    #[schemars(description = r#" - A list of scopes to grant to the key. At least one scope is required. See &#91;OAuth Scopes&#93;(https://tailscale.com/kb/1215/#scopes) for a list of available scopes. Only applies to OAuth clients."#)]
    pub scopes: Option<Vec<String>>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct CreateAuthKeyResponse {
    #[schemars(description = r#" - "#)]
    pub created: Option<String>,
    #[schemars(description = r#" - "#)]
    pub revoked: Option<String>,
    #[schemars(description = r#" - "#)]
    pub expires: Option<String>,
    #[schemars(description = r#" - A list of scopes granted to the key. Only applies to OAuth clients and API access tokens."#)]
    pub scopes: Option<Vec<String>>,
    #[schemars(description = r#" - "#)]
    pub id: Option<String>,
    #[schemars(description = r#" - The type of key. Can be one of \"auth\", \"client\" or \"api\". -\"auth\" refers to machine auth keys. -\"client\" refers to OAuth clients. -\"api\" refers to personal API access tokens or tokens generated using an OAuth client."#)]
    pub key_type: Option<String>,
    #[schemars(description = r#" - "#)]
    pub description: Option<String>,
    #[schemars(description = r#" - Duration in seconds until the key expires. Only applies to auth keys."#)]
    pub expiry_seconds: Option<f64>,
    #[schemars(description = r#" - A list of tags associated to the OAuth client. Auth keys created with this client must have these exact tags, or tags owned by the client's tags. Mandatory if the scopes include \"devices:core\" or \"auth_keys\". Only applies to OAuth clients."#)]
    pub tags: Option<Vec<String>>,
    #[schemars(description = r#" - `capabilities` is a mapping of resources to permissible actions."#)]
    pub capabilities: Option<serde_json::Value>,
    #[schemars(description = r#" - Response for a revoked (deleted) or expired key will have an `invalid` field set to true."#)]
    pub invalid: Option<bool>,
    #[schemars(description = r#" - The secret key material (only populated at creation time)."#)]
    pub key: Option<String>,
    #[schemars(description = r#" - ID of the user who created this key, empty for keys created by OAuth clients."#)]
    pub user_id: Option<String>,
}

impl IntoContents for CreateAuthKeyResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize CreateAuthKeyResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/keys` endpoint handler
/// Create an auth key or OAuth client
/// Creates a new &#91;auth key&#93;(https://tailscale.com/kb/1085/) or &#91;OAuth client&#93;(https://tailscale.com/kb/1215/) in the specified tailnet. The key will be associated with the user who owns the API access token used to make this call, or, if the call is made with an access token derived from an OAuth client, the key will be owned by the tailnet. Returns a JSON object with the generated key. The key should be recorded and kept safe and secure because it wields the capabilities or scopes specified in the request. The identity of the key is embedded in the key itself and can be used to perform operations on the key (e.g., revoking it or retrieving information about it). The full key can no longer be retrieved after the initial response. OAuth Scope: `auth_keys` grants access to create machine auth keys. OAuth Scope: `oauth_keys` grants access to create OAuth clients.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/keys
Parameters: CreateAuthKeyParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Keys"#]
pub async fn create_auth_key_handler(
    config: &Config,
    params: &CreateAuthKeyParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "create_auth_key",
        method = "GET",
        path = "/tailnet/{tailnet}/keys",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "create_auth_key"
    );
    let resp = get_endpoint_response::<_, CreateAuthKeyResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "create_auth_key",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "create_auth_key", error = ?e);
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
        let params = CreateAuthKeyParams {
        tailnet: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = CreateAuthKeyProperties {
        tags: None,
            expiry_seconds: None,
            key_type: None,
            description: None,
            capabilities: None,
            scopes: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
