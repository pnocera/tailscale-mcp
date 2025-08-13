//! Auto-generated handler for `/set_custom_device_posture_attributes` endpoint.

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

/// Auto-generated parameters struct for `/set_custom_device_posture_attributes` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetCustomDevicePostureAttributesParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    #[schemars(description = r#"The name of the posture attribute to set. This must be prefixed with `custom`: Keys have a maximum length of 50 characters including the namespace, and can only contain letters, numbers, underscores, and colon. Keys are case-sensitive. Keys must be unique, but are checked for uniqueness in a case-insensitive manner. For example, `custom:MyAttribute` and `custom:myattribute` cannot both be set within a single tailnet. All values for a given key need to be of the same type, which is determined when the first value is written for a given key. For example, `custom:myattribute` cannot have a numeric value (`87`) for one node and a string value (`\"78\"`) for another node within the same tailnet."#)]
    pub attribute_key: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for SetCustomDevicePostureAttributesParams {
    fn path() -> &'static str {
        "/device/{deviceId}/attributes/{attributeKey}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.attribute_key {
            params.insert("attribute_key".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/set_custom_device_posture_attributes` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct SetCustomDevicePostureAttributesProperties {
#[schemars(description = r#" - An optional comment indicating a reason why an attribute is set, which will be added to the audit log."#)]
    pub comment: Option<String>,
    #[schemars(description = r#" - A value can be either a string, number or boolean. A string value can have a maximum length of 50 characters, and can only contain letters, numbers, underscores, and periods. A number value is an integer and must be a JSON safe number (up to 2^53-1)."#)]
    pub value: Option<String>,
    #[schemars(description = r#" - An optional expiry time for a given posture attribute. If set, Tailscale will automatically remove the attribute within a few minutes after the specified time."#)]
    pub expiry: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct SetCustomDevicePostureAttributesResponse {
    #[schemars(description = r#" - Contains the expiry time for each posture attribute, if set."#)]
    pub expiries: Option<serde_json::Value>,
    #[schemars(description = r#" - Contains all the posture attributes assigned to a node. Attribute values can be strings, numbers or booleans."#)]
    pub attributes: Option<serde_json::Value>,
}

impl IntoContents for SetCustomDevicePostureAttributesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize SetCustomDevicePostureAttributesResponse to Content")]
    }
}

/// `/device/{deviceId}/attributes/{attributeKey}` endpoint handler
/// Set custom device posture attributes
/// Create or update a custom posture attribute on the specified device. User-managed attributes must be in the custom namespace, which is indicated by prefixing the attribute key with `custom:`. Custom device posture attributes are available for the Personal and Enterprise plans. OAuth Scope: `devices:posture_attributes`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used. - `attribute_key` (String, optional): The name of the posture attribute to set. This must be prefixed with `custom`: Keys have a maximum length of 50 characters including the namespace, and can only contain letters, numbers, underscores, and colon. Keys are case-sensitive. Keys must be unique, but are checked for uniqueness in a case-insensitive manner. For example, `custom:MyAttribute` and `custom:myattribute` cannot both be set within a single tailnet. All values for a given key need to be of the same type, which is determined when the first value is written for a given key. For example, `custom:myattribute` cannot have a numeric value (`87`) for one node and a string value (`\"78\"`) for another node within the same tailnet."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}/attributes/{attributeKey}
Parameters: SetCustomDevicePostureAttributesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn set_custom_device_posture_attributes_handler(
    config: &Config,
    params: &SetCustomDevicePostureAttributesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "set_custom_device_posture_attributes",
        method = "GET",
        path = "/device/{deviceId}/attributes/{attributeKey}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "set_custom_device_posture_attributes"
    );
    let resp = get_endpoint_response::<_, SetCustomDevicePostureAttributesResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "set_custom_device_posture_attributes",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "set_custom_device_posture_attributes", error = ?e);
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
        let params = SetCustomDevicePostureAttributesParams {
        device_id: None,
            attribute_key: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = SetCustomDevicePostureAttributesProperties {
        comment: None,
            value: None,
            expiry: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
