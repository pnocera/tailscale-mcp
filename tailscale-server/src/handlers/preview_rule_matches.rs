//! Auto-generated handler for `/preview_rule_matches` endpoint.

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

/// Auto-generated parameters struct for `/preview_rule_matches` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct PreviewRuleMatchesParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"Specify for which type of resource (user or IP port) matching rules are to be fetched. Read about &#91;previewing changes in the admin console&#93;(https://tailscale.com/kb/1018/#previewing-changes). OAuth Scope: `policy_file:read`."#)]
    pub r#type: Option<String>,
    #[schemars(description = r#"-If `type` is `user`, provide the email of a valid user with registered machines. -If `type` is `ipport`, provide an IP address + port: `10.0.0.1:80`. The supplied policy file is queried with this parameter to determine which rules match."#)]
    pub preview_for: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for PreviewRuleMatchesParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/acl/preview"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.r#type {
            params.insert("type".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.preview_for {
            params.insert("preview_for".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/preview_rule_matches` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct PreviewRuleMatchesProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct PreviewRuleMatchesResponse {
    #[schemars(description = r#" - Echoes the `previewFor` provided in the request."#)]
    pub preview_for: Option<String>,
    #[schemars(description = r#" - "#)]
    pub matches: Option<Vec<serde_json::Value>>,
    #[schemars(description = r#" - Echoes the `type` provided in the request."#)]
    pub type_: Option<String>,
}

impl IntoContents for PreviewRuleMatchesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize PreviewRuleMatchesResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/acl/preview` endpoint handler
/// Preview rule matches
/// When given a user or IP port to match against, returns the tailnet policy rules that apply to that resource, without saving the policy file to the server.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `type` (String, optional): Specify for which type of resource (user or IP port) matching rules are to be fetched. Read about &#91;previewing changes in the admin console&#93;(https://tailscale.com/kb/1018/#previewing-changes). OAuth Scope: `policy_file:read`. - `preview_for` (String, optional): -If `type` is `user`, provide the email of a valid user with registered machines. -If `type` is `ipport`, provide an IP address + port: `10.0.0.1:80`. The supplied policy file is queried with this parameter to determine which rules match."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/acl/preview
Parameters: PreviewRuleMatchesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: PolicyFile"#]
pub async fn preview_rule_matches_handler(
    config: &Config,
    params: &PreviewRuleMatchesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "preview_rule_matches",
        method = "GET",
        path = "/tailnet/{tailnet}/acl/preview",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "preview_rule_matches"
    );
    let resp = get_endpoint_response::<_, PreviewRuleMatchesResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "preview_rule_matches",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "preview_rule_matches", error = ?e);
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
        let params = PreviewRuleMatchesParams {
        tailnet: None,
            r#type: None,
            preview_for: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = PreviewRuleMatchesProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
