//! Auto-generated handler for `/get_log_streaming_status` endpoint.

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

/// Auto-generated parameters struct for `/get_log_streaming_status` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetLogStreamingStatusParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"The type of log."#)]
    pub log_type: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetLogStreamingStatusParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/logging/{logType}/stream/status"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.log_type {
            params.insert("log_type".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_log_streaming_status` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetLogStreamingStatusProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetLogStreamingStatusResponse {
    #[schemars(description = r#" - Total bytes published across all requests."#)]
    pub num_bytes_sent: Option<i32>,
    #[schemars(description = r#" - The total number of requests made to the streaming endpoint."#)]
    pub num_total_requests: Option<i32>,
    #[schemars(description = r#" - The exponentially weighted moving average rate at which data is being streamed to the endpoint, in bytes per second."#)]
    pub rate_bytes_sent: Option<f64>,
    #[schemars(description = r#" - The most recent error (if any)."#)]
    pub last_error: Option<String>,
    #[schemars(description = r#" - The exponentially weighted moving average rate at which entries are being sent to the endpoint, in entries per second."#)]
    pub rate_entries_sent: Option<f64>,
    #[schemars(description = r#" - The total number of requests to the streaming endpoint that have failed."#)]
    pub num_failed_requests: Option<i32>,
    #[schemars(description = r#" - The number of spoofed entries published. A spoofed entry is one that failed to validate because we did not see receive a matching flow log from the other side of the connection."#)]
    pub num_spoofed_entries: Option<i32>,
    #[schemars(description = r#" - The size of the largest single request body."#)]
    pub max_body_size: Option<i32>,
    #[schemars(description = r#" - The exponentially weighted moving average rate at which requests are failing, in requests per second."#)]
    pub rate_failed_requests: Option<f64>,
    #[schemars(description = r#" - The total number of entries published."#)]
    pub num_entries_sent: Option<i32>,
    #[schemars(description = r#" - The exponentially weighted moving average rate at which requests are being made to the endpoint, in requests per second."#)]
    pub rate_total_requests: Option<f64>,
    #[schemars(description = r#" - Timestamp of the most recent publishing activity, in RFC 3339 format."#)]
    pub last_activity: Option<String>,
}

impl IntoContents for GetLogStreamingStatusResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetLogStreamingStatusResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/logging/{logType}/stream/status` endpoint handler
/// Get log streaming status
/// Retrieve the log streaming status for the provided log type. OAuth Scope: `log_streaming:read`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `log_type` (String, optional): The type of log."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/logging/{logType}/stream/status
Parameters: GetLogStreamingStatusParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Logging"#]
pub async fn get_log_streaming_status_handler(
    config: &Config,
    params: &GetLogStreamingStatusParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_log_streaming_status",
        method = "GET",
        path = "/tailnet/{tailnet}/logging/{logType}/stream/status",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_log_streaming_status"
    );
    let resp = get_endpoint_response::<_, GetLogStreamingStatusResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_log_streaming_status",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_log_streaming_status", error = ?e);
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
        let params = GetLogStreamingStatusParams {
        tailnet: None,
            log_type: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetLogStreamingStatusProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
