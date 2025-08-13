//! Auto-generated handler for `/test_webhook` endpoint.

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

/// Auto-generated parameters struct for `/test_webhook` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct TestWebhookParams {
#[schemars(description = r#"ID for the webhook endpoint."#)]
    pub endpoint_id: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for TestWebhookParams {
    fn path() -> &'static str {
        "/webhooks/{endpointId}/test"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.endpoint_id {
            params.insert("endpoint_id".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/test_webhook` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct TestWebhookProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct TestWebhookResponse(pub serde_json::Value);

impl IntoContents for TestWebhookResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize TestWebhookResponse to Content")]
    }
}

/// `/webhooks/{endpointId}/test` endpoint handler
/// Test a webhook
/// Test a specific webhook by sending out a test event to the endpoint URL. This endpoint queues the event which is sent out asynchronously. If your webhook is configured correctly, within a few seconds your webhook endpoint should receive an event with type of \"test\". OAuth Scope: `webhooks`.
#[doc = r#" - `endpoint_id` (String, optional): ID for the webhook endpoint."#]
#[doc = r#"Verb: GET
Path: /webhooks/{endpointId}/test
Parameters: TestWebhookParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Webhooks"#]
pub async fn test_webhook_handler(
    config: &Config,
    params: &TestWebhookParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "test_webhook",
        method = "GET",
        path = "/webhooks/{endpointId}/test",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "test_webhook"
    );
    let resp = get_endpoint_response::<_, TestWebhookResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "test_webhook",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "test_webhook", error = ?e);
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
        let params = TestWebhookParams {
        endpoint_id: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = TestWebhookProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
