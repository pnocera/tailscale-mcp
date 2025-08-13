//! Auto-generated handler for `/get_device` endpoint.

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

/// Auto-generated parameters struct for `/get_device` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetDeviceParams {
#[schemars(description = r#"ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used."#)]
    pub device_id: Option<String>,
    #[schemars(description = r#"Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#)]
    pub fields: Option<String>,
    }

// Implement Endpoint for generic handler
impl Endpoint for GetDeviceParams {
    fn path() -> &'static str {
        "/device/{deviceId}"
    }

    fn get_params(&self) -> HashMap<String, String> {
        let mut params = HashMap::new();
        
        if let Some(val) = &self.device_id {
            params.insert("device_id".to_string(), val.to_string());
        }
        
        if let Some(val) = &self.fields {
            params.insert("fields".to_string(), val.to_string());
        }
        
        params
    }
}

/// Auto-generated properties struct for `/get_device` endpoint.
/// Spec: 
#[derive(Clone, Debug, Default, Deserialize, Serialize, JsonSchema, ToSchema)]
pub struct GetDeviceProperties {
}
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, ToSchema)]
pub struct GetDeviceResponse {
    #[schemars(description = r#" - 'true' if the keys for the device will not expire. Learn more at https://tailscale.com/kb/1028/."#)]
    pub key_expiry_disabled: Option<bool>,
    #[schemars(description = r#" - The expiration date of the device's auth key. Learn more about key expiry at https://tailscale.com/kb/1028/."#)]
    pub expires: Option<String>,
    #[schemars(description = r#" - Indicates an issue with the tailnet lock node-key signature on this device. This field is only populated when tailnet lock is enabled."#)]
    pub tailnet_lock_error: Option<String>,
    #[schemars(description = r#" - The user who registered the node. For untagged nodes, this user is the device owner."#)]
    pub user: Option<String>,
    #[schemars(description = r#" - The date on which the device was added to the tailnet; this is empty for external devices."#)]
    pub created: Option<String>,
    #[schemars(description = r#" - The subnet routes for this device that have been approved by a tailnet admin. Learn more about subnet routes at https://tailscale.com/kb/1019/."#)]
    pub enabled_routes: Option<Vec<String>>,
    #[schemars(description = r#" - clientConnectivity provides a report on the device's current physical network conditions."#)]
    pub client_connectivity: Option<serde_json::Value>,
    #[schemars(description = r#" - When device was last active on the tailnet."#)]
    pub last_seen: Option<String>,
    #[schemars(description = r#" - For internal use and is not required for any API operations. This value is empty for external devices."#)]
    pub machine_key: Option<String>,
    #[schemars(description = r#" - The MagicDNS name of the device. Learn more about MagicDNS at https://tailscale.com/kb/1081/."#)]
    pub name: Option<String>,
    #[schemars(description = r#" - 'true' if the device is ephemeral. Learn more about ephemeral nodes at https://tailscale.com/kb/1111/ephemeral-nodes."#)]
    pub is_ephemeral: Option<bool>,
    #[schemars(description = r#" - The legacy identifier for a device; you can supply this value wherever &#123;deviceId&#125; is indicated in the endpoint. Note that although \"id\" is still accepted, \"nodeId\" is preferred."#)]
    pub id: Option<String>,
    #[schemars(description = r#" - The operating system that the device is running."#)]
    pub os: Option<String>,
    #[schemars(description = r#" - > ⓘ This field is available for &#91;Enterprise plans&#93;(/pricing). Contains extra identifiers from the device when the tailnet it is connected to has device posture identification collection enabled. If the device has not opted-in to posture identification collection, this will contain &#123;\"disabled\": true&#125;. Learn more about posture identity at https://tailscale.com/kb/1326/device-identity."#)]
    pub posture_identity: Option<serde_json::Value>,
    #[schemars(description = r#" - The node's tailnet lock key. Every node generates a tailnet lock key (so the value will be present) even if tailnet lock is not enabled. Learn more about tailnet lock at https://tailscale.com/kb/1226/."#)]
    pub tailnet_lock_key: Option<String>,
    #[schemars(description = r#" - 'true', indicates that multiple devices are currently connected using the same node key, which is usually a sign of node state being copied between machines. If only one device is connected using this node's key, the field is omitted. If the number of live connections goes back to 0 or 1, this field is also omitted, meaning it's not sticky. In case an attacker steals node state from a legitimate node, they can mask their activities by not connecting concurrently with the legitimate node."#)]
    pub multiple_connections: Option<bool>,
    #[schemars(description = r#" - A list of Tailscale IP addresses for the device, including both IPv4 (formatted as 100.x.y.z) and IPv6 (formatted as fd7a:115c:a1e0:a:b:c:d:e) addresses."#)]
    pub addresses: Option<Vec<String>>,
    #[schemars(description = r#" - The version of the Tailscale client software; this is empty for external devices."#)]
    pub client_version: Option<String>,
    #[schemars(description = r#" - The machine name in the admin console. Learn more about machine names at https://tailscale.com/kb/1098/."#)]
    pub hostname: Option<String>,
    #[schemars(description = r#" - 'true', indicates that a device is not a member of the tailnet, but is shared in to the tailnet; if 'false', the device is a member of the tailnet. Learn more about node sharing at https://tailscale.com/kb/1084/."#)]
    pub is_external: Option<bool>,
    #[schemars(description = r#" - The preferred identifier for a device; supply this value wherever &#123;deviceId&#125; is indicated in the endpoint."#)]
    pub node_id: Option<String>,
    #[schemars(description = r#" - Mostly for internal use, required for select operations, such as adding a node to a locked tailnet. Learn about tailnet locks at https://tailscale.com/kb/1226/."#)]
    pub node_key: Option<String>,
    #[schemars(description = r#" - 'true' if the device is not allowed to accept any connections over Tailscale, including pings. Learn more in the \"Allow incoming connections\" section of https://tailscale.com/kb/1072/."#)]
    pub blocks_incoming_connections: Option<bool>,
    #[schemars(description = r#" - The subnets this device requests to expose. Learn more about subnet routes at https://tailscale.com/kb/1019/."#)]
    pub advertised_routes: Option<Vec<String>>,
    #[schemars(description = r#" - Lets you assign an identity to a device that is separate from human users, and use it as part of an ACL to restrict access. Once a device is tagged, the tag is the owner of that device. A single node can have multiple tags assigned. This value is empty for external devices. Learn more about tags at https://tailscale.com/kb/1068/."#)]
    pub tags: Option<Vec<String>>,
    #[schemars(description = r#" - 'true' if a Tailscale client version upgrade is available. This value is empty for external devices."#)]
    pub update_available: Option<bool>,
    #[schemars(description = r#" - 'true' if the device has been authorized to join the tailnet; otherwise, 'false'. Learn more about device authorization at https://tailscale.com/kb/1099/."#)]
    pub authorized: Option<bool>,
}

impl IntoContents for GetDeviceResponse {
    fn into_contents(self) -> Vec<Content> {
        // Convert the response into a Vec<Content> as expected by MCP
        // Panics only if serialization fails, which should be impossible for valid structs
        vec![Content::json(self).expect("Failed to serialize GetDeviceResponse to Content")]
    }
}

/// `/device/{deviceId}` endpoint handler
/// Get a device
/// Retrieve the details for the specified device. OAuth Scope: `devices:core:read`.
#[doc = r#" - `device_id` (String, optional): ID of the device. Using the device's `nodeId` is preferred, but its numeric `id` value can also be used. - `fields` (String, optional): Optionally controls whether the response returns **all** fields or only a predefined subset of fields. Currently, there are two supported options: -**`all`:** return all fields in the response -**`default`:** return the following fields -`addresses` -`id` -`nodeId` -`user` -`name` -`hostname` -`clientVersion` -`updateAvailable` -`os` -`created` -`lastSeen` -`keyExpiryDisabled` -`expires` -`authorized` -`isExternal` -`machineKey` -`nodeKey` -`blocksIncomingConnections` -`tailnetLockKey` -`tailnetLockError` -`tags` -`isEphemeral` If the `fields` parameter is not supplied, then the default (limited fields) option is used."#]
#[doc = r#"Verb: GET
Path: /device/{deviceId}
Parameters: GetDeviceParams
Responses:
    200: Successful Operation
    400: Bad input parameter
    500: Internal Server Error
    502: Bad Gateway
    503: Service Unavailable
    504: Gateway Timeout
Tag: Devices"#]
pub async fn get_device_handler(
    config: &Config,
    params: &GetDeviceParams,
) -> Result<CallToolResult, agenterra_rmcp::Error> {
    // Log incoming request parameters and request details as structured JSON
    info!(
        target = "handler",
        event = "incoming_request",
        endpoint = "get_device",
        method = "GET",
        path = "/device/{deviceId}",
        params = serde_json::to_string(params).unwrap_or_else(|e| {
            warn!("Failed to serialize request params: {e}");
            "{}".to_string()
        })
    );
    debug!(
        target = "handler",
        event = "before_api_call",
        endpoint = "get_device"
    );
    let resp = get_endpoint_response::<_, GetDeviceResponse>(config, params).await;

    match &resp {
        Ok(r) => {
            info!(
                target = "handler",
                event = "api_response",
                endpoint = "get_device",
                response = ?r
            );
        }
        Err(e) => {
            error!(target = "handler", event = "api_error", endpoint = "get_device", error = ?e);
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
        let params = GetDeviceParams {
        device_id: None,
            fields: None,
            };
        let _ = serde_json::to_string(&params).expect("Serializing test params should not fail");
    }

    #[test]
    fn test_properties_struct_serialization() {
        let props = GetDeviceProperties {
        };
        let _ = serde_json::to_string(&props).expect("Serializing test properties should not fail");
    }
}
