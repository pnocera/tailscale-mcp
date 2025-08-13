//! Auto-generated handler for `/resend_contact_verification_email` endpoint.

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

/// Auto-generated parameters struct for `/resend_contact_verification_email` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendContactVerificationEmailParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"Type of contact."#)]
    pub contact_type: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for ResendContactVerificationEmailParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/contacts/{contactType}/resend-verification-email"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.contact_type {
            params.insert("contact_type".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/resend_contact_verification_email` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ResendContactVerificationEmailProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ResendContactVerificationEmailResponse(pub serde_json::Value);

impl IntoContents for ResendContactVerificationEmailResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ResendContactVerificationEmailResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/contacts/{contactType}/resend-verification-email` endpoint handler
/// Resend verification email
/// Resends the verification email for this contact, if and only if verification is still pending. OAuth Scope: `account_settings`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `contact_type` (String, optional): Type of contact."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/contacts/{contactType}/resend-verification-email
Parameters: ResendContactVerificationEmailParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Contacts"#]
pub async fn resend_contact_verification_email_handler(
    config: &Config,
    params: &ResendContactVerificationEmailParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "resend_contact_verification_email",
        method = "GET",
        path = "/tailnet/{tailnet}/contacts/{contactType}/resend-verification-email",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "resend_contact_verification_email"
    );
    let resp = get_endpoint_response::<_, ResendContactVerificationEmailResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "resend_contact_verification_email",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "resend_contact_verification_email", error = ?e);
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
        let params = ResendContactVerificationEmailParams {
        tailnet: None,
            contact_type: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = ResendContactVerificationEmailProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
