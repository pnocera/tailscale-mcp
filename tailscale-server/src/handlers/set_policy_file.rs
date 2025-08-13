//! Auto-generated handler for `/set_policy_file` endpoint.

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

/// Auto-generated parameters struct for `/set_policy_file` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetPolicyFileParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"Response is encoded as JSON if `application/json` is requested, otherwise HuJSON will be returned."#)]
    pub accept: Option<String>,
    #[schemars(description = r#"This is a safety mechanism to avoid overwriting other users' updates to the tailnet policy file. -Set the `If-Match` value to that of the `ETag` header returned in a `GET` request to `/api/v2/tailnet/&#123;tailnet&#125;/acl`. Tailscale compares the `ETag` value in your request to that of the current tailnet file and only replaces the file if there's a match. (A mismatch indicates that another update has been made to the file.) For example: `-H \"If-Match: \\\"e0b2816b418\\\"\"`. -Alternately, set the `If-Match` value to `ts-default` to ensure that the policy file is replaced *only if the current policy file is still the untouched default created automatically* for each tailnet. For example: `-H \"If-Match: \\\"ts-default\\\"\"`."#)]
    pub if_match: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for SetPolicyFileParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/acl"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.accept {
            params.insert("accept".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.if_match {
            params.insert("if_match".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/set_policy_file` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetPolicyFileProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct SetPolicyFileResponse {
}

impl IntoContents for SetPolicyFileResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize SetPolicyFileResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/acl` endpoint handler
/// Set policy file
/// Sets the ACL for the given tailnet. HuJSON and JSON are both accepted inputs. An `If-Match` header can be set to avoid missed updates. On success, returns the updated ACL in JSON or HuJSON according to the `Accept` header. Otherwise, errors are returned for incorrectly defined ACLs, ACLs with failing tests on attempted updates, and mismatched `If-Match` header and `ETag`. Learn more about &#91;policy file ACL syntax&#93;(https://tailscale.com/kb/1337/acl-syntax). OAuth Scope: `policy_file`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `accept` (String, optional): Response is encoded as JSON if `application/json` is requested, otherwise HuJSON will be returned. - `if_match` (String, optional): This is a safety mechanism to avoid overwriting other users' updates to the tailnet policy file. -Set the `If-Match` value to that of the `ETag` header returned in a `GET` request to `/api/v2/tailnet/&#123;tailnet&#125;/acl`. Tailscale compares the `ETag` value in your request to that of the current tailnet file and only replaces the file if there's a match. (A mismatch indicates that another update has been made to the file.) For example: `-H \"If-Match: \\\"e0b2816b418\\\"\"`. -Alternately, set the `If-Match` value to `ts-default` to ensure that the policy file is replaced *only if the current policy file is still the untouched default created automatically* for each tailnet. For example: `-H \"If-Match: \\\"ts-default\\\"\"`."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/acl
Parameters: SetPolicyFileParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: PolicyFile"#]
pub async fn set_policy_file_handler(
    config: &Config,
    params: &SetPolicyFileParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "set_policy_file",
        method = "GET",
        path = "/tailnet/{tailnet}/acl",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "set_policy_file"
    );
    let resp = get_endpoint_response::<_, SetPolicyFileResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "set_policy_file",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "set_policy_file", error = ?e);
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
        let params = SetPolicyFileParams {
        tailnet: None,
            accept: None,
            if_match: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = SetPolicyFileProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
