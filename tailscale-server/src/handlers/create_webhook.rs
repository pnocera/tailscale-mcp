//! Auto-generated handler for `/create_webhook` endpoint.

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

/// Auto-generated parameters struct for `/create_webhook` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateWebhookParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for CreateWebhookParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/webhooks"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/create_webhook` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct CreateWebhookProperties {
#[schemars(description = r#" - The endpoint that events are sent to from Tailscale via POST requests."#)]
    pub endpoint_url: Option<String>,
    #[schemars(description = r#" - The list of subscribed events that trigger POST requests to the configured endpoint URL. Learn more about &#91;webhook events&#93;(/kb/1213/webhooks#events)."#)]
    pub subscriptions: Option<Vec<String>>,
    #[schemars(description = r#" - The provider type for the webhook destination, or an empty string if none are applicable. Outgoing webhook events are sent in the format expected by the provider type if non-empty."#)]
    pub provider_type: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct CreateWebhookResponse {
    #[schemars(description = r#" - ID of the webhook endpoint."#)]
    pub endpoint_id: Option<String>,
    #[schemars(description = r#" - The time the webhook endpoint was last modified."#)]
    pub last_modified: Option<String>,
    #[schemars(description = r#" - The webhook secret associated with the endpoint. Only populated on creation or when the secret is rotated. This secret is used for generating the `Tailscale-Webhook-Signature` header in requests sent to the endpoint URL. Learn more about &#91;verifying webhook event signatures&#93;(/kb/1213/webhooks#verifying-an-event-signature)."#)]
    pub secret: Option<String>,
    #[schemars(description = r#" - The time the webhook endpoint was created."#)]
    pub created: Option<String>,
    #[schemars(description = r#" - The endpoint that events are sent to from Tailscale via POST requests."#)]
    pub endpoint_url: Option<String>,
    #[schemars(description = r#" - The provider type for the webhook destination, or an empty string if none are applicable. Outgoing webhook events are sent in the format expected by the provider type if non-empty."#)]
    pub provider_type: Option<String>,
    #[schemars(description = r#" - The login name for the creator of the webhook endpoint. In some cases, such as webhooks created with an OAuth client, this can be blank."#)]
    pub creator_login_name: Option<String>,
    #[schemars(description = r#" - The list of subscribed events that trigger POST requests to the configured endpoint URL. Learn more about &#91;webhook events&#93;(/kb/1213/webhooks#events)."#)]
    pub subscriptions: Option<Vec<String>>,
}

impl IntoContents for CreateWebhookResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize CreateWebhookResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/webhooks` endpoint handler
/// Create a webhook
/// Create a webhook within a tailnet. OAuth Scope: `webhooks`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/webhooks
Parameters: CreateWebhookParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Webhooks"#]
pub async fn create_webhook_handler(
    config: &Config,
    params: &CreateWebhookParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "create_webhook",
        method = "GET",
        path = "/tailnet/{tailnet}/webhooks",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "create_webhook"
    );
    let resp = get_endpoint_response::<_, CreateWebhookResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "create_webhook",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "create_webhook", error = ?e);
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
        let params = CreateWebhookParams {
        tailnet: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = CreateWebhookProperties {
        endpoint_url: None,
            subscriptions: None,
            provider_type: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
