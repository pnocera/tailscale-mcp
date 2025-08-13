//! Auto-generated handler for `/list_tailnet_devices` endpoint.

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

/// Auto-generated parameters struct for `/list_tailnet_devices` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ListTailnetDevicesParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    #[schemars(description = r#"Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#)]
    pub fields: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for ListTailnetDevicesParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/devices"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.fields {
            params.insert("fields".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/list_tailnet_devices` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct ListTailnetDevicesProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct ListTailnetDevicesResponse {
    #[schemars(description = r#" - "#)]
    pub devices: Option<Vec<serde_json::Value>>,
}

impl IntoContents for ListTailnetDevicesResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize ListTailnetDevicesResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/devices` endpoint handler
/// List tailnet devices
/// Lists the devices in a tailnet. OAuth Scope: `devices:core:read`.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name). - `fields` (String, optional): Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/devices
Parameters: ListTailnetDevicesParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn list_tailnet_devices_handler(
    config: &Config,
    params: &ListTailnetDevicesParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "list_tailnet_devices",
        method = "GET",
        path = "/tailnet/{tailnet}/devices",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "list_tailnet_devices"
    );
    let resp = get_endpoint_response::<_, ListTailnetDevicesResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "list_tailnet_devices",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "list_tailnet_devices", error = ?e);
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
        let params = ListTailnetDevicesParams {
        tailnet: None,
            fields: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = ListTailnetDevicesProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
