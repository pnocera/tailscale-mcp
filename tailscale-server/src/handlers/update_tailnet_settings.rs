//! Auto-generated handler for `/update_tailnet_settings` endpoint.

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

/// Auto-generated parameters struct for `/update_tailnet_settings` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateTailnetSettingsParams {
#[schemars(description = r#"The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#)]
    pub tailnet: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for UpdateTailnetSettingsParams {
    fn path() -> &'static str {
        "/tailnet/{tailnet}/settings"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.tailnet {
            params.insert("tailnet".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/update_tailnet_settings` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct UpdateTailnetSettingsProperties {
#[schemars(description = r#" - Whether &#91;network flog logs&#93;(/kb/1219/network-flow-logs) are enabled for the tailnet."#)]
    pub network_flow_logging_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;device approval&#93;(/kb/1099/device-approval) is enabled for the tailnet."#)]
    pub devices_approval_on: Option<bool>,
    #[schemars(description = r#" - Prevents users from editing policies in the admin console to avoid conflicts with external management workflows like GitOps or Terraform."#)]
    pub acls_externally_managed_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;regional routing&#93;(/kb/1115/high-availability#regional-routing) is enabled for the tailnet."#)]
    pub regional_routing_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;auto updates&#93;(/kb/1067/update#auto-updates) are enabled for devices that belong to this tailnet."#)]
    pub devices_auto_updates_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;identity collection&#93;(/kb/1326/device-identity) is enabled for &#91;device posture&#93;(/kb/1288/device-posture) integrations for the tailnet."#)]
    pub posture_identity_collection_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;user approval&#93;(/kb/1239/user-approval) is enabled for this tailnet."#)]
    pub users_approval_on: Option<bool>,
    #[schemars(description = r#" - The &#91;key expiry&#93;(/kb/1028/key-expiry) duration for devices on this tailnet."#)]
    pub devices_key_duration_days: Option<i32>,
    #[schemars(description = r#" - Which user roles are allowed to &#91;join external tailnets&#93;(/kb/1271/invite-any-user)."#)]
    pub users_role_allowed_to_join_external_tailnets: Option<String>,
    #[schemars(description = r#" - Link to the external tailnet policy definition or management solution for this tailnet."#)]
    pub acls_external_link: Option<String>,
    }
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct UpdateTailnetSettingsResponse {
    #[schemars(description = r#" - Whether &#91;auto updates&#93;(/kb/1067/update#auto-updates) are enabled for devices that belong to this tailnet."#)]
    pub devices_auto_updates_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;device approval&#93;(/kb/1099/device-approval) is enabled for the tailnet."#)]
    pub devices_approval_on: Option<bool>,
    #[schemars(description = r#" - Which user roles are allowed to &#91;join external tailnets&#93;(/kb/1271/invite-any-user)."#)]
    pub users_role_allowed_to_join_external_tailnets: Option<String>,
    #[schemars(description = r#" - Link to the external tailnet policy definition or management solution for this tailnet."#)]
    pub acls_external_link: Option<String>,
    #[schemars(description = r#" - Whether &#91;identity collection&#93;(/kb/1326/device-identity) is enabled for &#91;device posture&#93;(/kb/1288/device-posture) integrations for the tailnet."#)]
    pub posture_identity_collection_on: Option<bool>,
    #[schemars(description = r#" - Prevents users from editing policies in the admin console to avoid conflicts with external management workflows like GitOps or Terraform."#)]
    pub acls_externally_managed_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;regional routing&#93;(/kb/1115/high-availability#regional-routing) is enabled for the tailnet."#)]
    pub regional_routing_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;user approval&#93;(/kb/1239/user-approval) is enabled for this tailnet."#)]
    pub users_approval_on: Option<bool>,
    #[schemars(description = r#" - Whether &#91;network flog logs&#93;(/kb/1219/network-flow-logs) are enabled for the tailnet."#)]
    pub network_flow_logging_on: Option<bool>,
    #[schemars(description = r#" - The &#91;key expiry&#93;(/kb/1028/key-expiry) duration for devices on this tailnet."#)]
    pub devices_key_duration_days: Option<i32>,
}

impl IntoContents for UpdateTailnetSettingsResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize UpdateTailnetSettingsResponse to Content")]
    }
}

/// `/tailnet/{tailnet}/settings` endpoint handler
/// Update tailnet settings
/// Update the settings for a specific tailnet. OAuth Scope: `feature_settings`-required to update all settings except those governed by the below scopes. OAuth Scope: `logs:network`-required to update the `networkFlowLoggingOn` setting. OAuth Scope: `policy_file`-required to update the `aclsExternallyManagedOn` & `aclsExternalLink` settings.
#[doc = r#" - `tailnet` (String, optional): The tailnet organization name. When specifying a tailnet in the API, you can: -Provide a dash (`-`) to reference the default tailnet of the access token being used to make the API call. This is the best option for most users. Your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/-/...\" ``` -Provide the **organization** name found on the **&#91;General Settings&#93;(https://login.tailscale.com/admin/settings/general)** page of the Tailscale admin console (not to be confused with the \"tailnet name\" found in the DNS tab). For example, if your organization name is `alice@example.com`, your API calls would start: ```sh curl \"https://api.tailscale.com/api/v2/tailnet/alice@example.com/...\" ``` Learn more about &#91;tailnet organization names&#93;(https://tailscale.com/kb/1217/tailnet-name#organization-name)."#]
#[doc = r#"Verb: GET
Path: /tailnet/{tailnet}/settings
Parameters: UpdateTailnetSettingsParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: TailnetSettings"#]
pub async fn update_tailnet_settings_handler(
    config: &Config,
    params: &UpdateTailnetSettingsParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "update_tailnet_settings",
        method = "GET",
        path = "/tailnet/{tailnet}/settings",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "update_tailnet_settings"
    );
    let resp = get_endpoint_response::<_, UpdateTailnetSettingsResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "update_tailnet_settings",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "update_tailnet_settings", error = ?e);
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
        let params = UpdateTailnetSettingsParams {
        tailnet: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = UpdateTailnetSettingsProperties {
        network_flow_logging_on: None,
            devices_approval_on: None,
            acls_externally_managed_on: None,
            regional_routing_on: None,
            devices_auto_updates_on: None,
            posture_identity_collection_on: None,
            users_approval_on: None,
            devices_key_duration_days: None,
            users_role_allowed_to_join_external_tailnets: None,
            acls_external_link: None,
            };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
