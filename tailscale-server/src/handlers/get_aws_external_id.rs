//! Auto-generated handler for `/get_aws_external_id` endpoint.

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

/// Auto-generated parameters struct for `/get_aws_external_id` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetAwsExternalIdParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetAwsExternalIdParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/aws-external-id"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_aws_external_id` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetAwsExternalIdProperties {
#[schemars(description = r#" - If set to true, this same AWS external id will be returned on future calls to this endpoint, if and only if those calls also mark `reusable` as true, and the ID has not yet been linked with an AWS account."#)]
    pub reusable: Option<bool>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetAwsExternalIdResponse {
    #[schemars(description = r#" - The AWS account id that Tailscale will supply to AWS when authenticating using role-based authentication."#)]
    pub tailscale_aws_account_id: Option<String>,
    #[schemars(description = r#" - The external id that Tailscale will supply to AWS when authenticating using role-based authentication."#)]
    pub external_id: Option<String>,
}

impl IntoContents for GetAwsExternalIdResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetAwsExternalIdResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/aws-external-id` endpoint handler
/// Create or get AWS external id
/// Get an AWS external id to use for streaming tailnet logs to S3 using role-based authentication, creating a new one for this tailnet when necessary. OAuth Scope: `log_streaming`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/aws-external-id
Parameters: GetAwsExternalIdParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Logging"#]
pub async fn get_aws_external_id_handler(
    config: &Config,
    params: &GetAwsExternalIdParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_aws_external_id",
        method = "GET",
        path = "/tailnet/{tailnet}/aws-external-id",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_aws_external_id"
    );
    let resp = get_endpoint_response::<_, GetAwsExternalIdResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_aws_external_id",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_aws_external_id", error = ?e);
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
        let params = GetAwsExternalIdParams {
        tailnet: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetAwsExternalIdProperties {
        reusable: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
