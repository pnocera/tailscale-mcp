//! Auto-generated handler for `/set_log_streaming_configuration` endpoint.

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

/// Auto-generated parameters struct for `/set_log_streaming_configuration` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetLogStreamingConfigurationParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"The type of log."#)]
    pub log_type: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for SetLogStreamingConfigurationParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/logging/{logType}/stream"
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

/// Auto-generated properties struct for `/set_log_streaming_configuration` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetLogStreamingConfigurationProperties {
#[schemars(description = r#" - The compression algorithm with which to compress logs. `none` disables compression. Defaults to `none`."#)]
    pub compression_format: Option<String>,
    #[schemars(description = r#" - The type of system to which logs are being streamed."#)]
    pub destination_type: Option<String>,
    #[schemars(description = r#" - The type of log for logging endpoints."#)]
    pub log_type: Option<String>,
    #[schemars(description = r#" - The AWS external id that Tailscale supplies when authenticating using role-based authentication. Populated if the destinationType is `s3` and `authenticationType` is `rolearn`. This corresponds to the `externalId` field obtained from &#91;tailnet/&#123;tailnet&#125;/aws-external-id&#93;(#tag/logging/POST/tailnet/&#123;tailnet&#125;/aws-external-id)."#)]
    pub s3external_id: Option<String>,
    #[schemars(description = r#" - What type of authentication to use for S3. Required if the destinationType is `s3`. Tailscale recommends using `rolearn`. See &#91;Amazon documentation&#93;(https://docs.aws.amazon.com/IAM/latest/UserGuide/id_roles_common-scenarios_third-party.html)."#)]
    pub s3authentication_type: Option<String>,
    #[schemars(description = r#" - The token/password with which log streams to this endpoint should be authenticated."#)]
    pub token: Option<String>,
    #[schemars(description = r#" - The S3 secret access key. Required if the destinationType is `s3` and `authenticationType` is `accesskey`."#)]
    pub s3secret_access_key: Option<String>,
    #[schemars(description = r#" - An optional S3 key prefix to prepend to the auto-generated S3 key name."#)]
    pub s3key_prefix: Option<String>,
    #[schemars(description = r#" - An optional number of minutes to wait in between uploading new logs. If the quantity of logs does not fit within a single upload, multiple uploads will be made."#)]
    pub upload_period_minutes: Option<i32>,
    #[schemars(description = r#" - The region in which the S3 bucket is located. Required if the destinationType is `s3`."#)]
    pub s3region: Option<String>,
    #[schemars(description = r#" - The S3 access key ID. Required if the destinationType is `s3` and `authenticationType` is `accesskey`."#)]
    pub s3access_key_id: Option<String>,
    #[schemars(description = r#" - The username with which log streams to this endpoint are authenticated."#)]
    pub user: Option<String>,
    #[schemars(description = r#" - The Role ARN that Tailscale should supply to AWS when authenticating using role-based authentication. Required if the destinationType is `s3` and `authenticationType` is `rolearn`."#)]
    pub s3role_arn: Option<String>,
    #[schemars(description = r#" - The URL to which log streams are being posted. If the DestinationType is `s3`, the URL may be (and often is) empty to use the official Amazon S3 endpoint."#)]
    pub url: Option<String>,
    #[schemars(description = r#" - The S3 bucket name. Required if the destinationType is `s3`."#)]
    pub s3bucket: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct SetLogStreamingConfigurationResponse(pub serde_json::Value);

impl IntoContents for SetLogStreamingConfigurationResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize SetLogStreamingConfigurationResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/logging/{logType}/stream` endpoint handler
/// Set log streaming configuration
/// Set the log streaming configuration for the provided log type. OAuth Scope: `log_streaming`. `device_invites` and `policy_file` are also required if streaming to a &#91;private endpoint&#93;(https://tailscale.com/kb/1255/log-streaming#private-endpoints).
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `log_type` (String, optional): The type of log."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/logging/{logType}/stream
Parameters: SetLogStreamingConfigurationParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Logging"#]
pub async fn set_log_streaming_configuration_handler(
    config: &Config,
    params: &SetLogStreamingConfigurationParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "set_log_streaming_configuration",
        method = "GET",
        path = "/tailnet/{tailnet}/logging/{logType}/stream",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "set_log_streaming_configuration"
    );
    let resp = get_endpoint_response::<_, SetLogStreamingConfigurationResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "set_log_streaming_configuration",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "set_log_streaming_configuration", error = ?e);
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
        let params = SetLogStreamingConfigurationParams {
        tailnet: None,
            log_type: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = SetLogStreamingConfigurationProperties {
        compression_format: None,
            destination_type: None,
            log_type: None,
            s3external_id: None,
            s3authentication_type: None,
            token: None,
            s3secret_access_key: None,
            s3key_prefix: None,
            upload_period_minutes: None,
            s3region: None,
            s3access_key_id: None,
            user: None,
            s3role_arn: None,
            url: None,
            s3bucket: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
