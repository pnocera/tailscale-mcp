//! Do not edit by hand.
//! Auto-generated handler stubs for MCP endpoints.
// MCP auto-generated: Endpoint handler modules
pub mod accept_device_invite;
pub mod get_device_invite;
pub mod delete_device_invite;
pub mod resend_device_invite;
pub mod get_device;
pub mod delete_device;
pub mod get_device_posture_attributes;
pub mod set_custom_device_posture_attributes;
pub mod delete_custom_device_posture_attributes;
pub mod authorize_device;
pub mod list_device_invites;
pub mod create_device_invites;
pub mod expire_device_key;
pub mod set_device_ip;
pub mod update_device_key;
pub mod set_device_name;
pub mod list_device_routes;
pub mod set_device_routes;
pub mod set_device_tags;
pub mod get_posture_integration;
pub mod delete_posture_integration;
pub mod update_posture_integration;
pub mod get_policy_file;
pub mod set_policy_file;
pub mod preview_rule_matches;
pub mod validate_and_test_policy_file;
pub mod get_aws_external_id;
pub mod validate_aws_external_id;
pub mod get_contacts;
pub mod update_contact;
pub mod resend_contact_verification_email;
pub mod list_tailnet_devices;
pub mod list_dns_nameservers;
pub mod set_dns_nameservers;
pub mod get_dns_preferences;
pub mod set_dns_preferences;
pub mod list_dns_search_paths;
pub mod set_dns_search_paths;
pub mod get_split_dns;
pub mod set_split_dns;
pub mod update_split_dns;
pub mod list_tailnet_keys;
pub mod create_auth_key;
pub mod get_key;
pub mod delete_key;
pub mod list_configuration_audit_logs;
pub mod list_network_flow_logs;
pub mod get_log_streaming_configuration;
pub mod set_log_streaming_configuration;
pub mod disable_log_streaming;
pub mod get_log_streaming_status;
pub mod get_posture_integrations;
pub mod create_posture_integration;
pub mod get_tailnet_settings;
pub mod update_tailnet_settings;
pub mod list_user_invites;
pub mod create_user_invites;
pub mod list_users;
pub mod list_webhooks;
pub mod create_webhook;
pub mod get_user_invite;
pub mod delete_user_invite;
pub mod resend_user_invite;
pub mod get_user;
pub mod approve_user;
pub mod delete_user;
pub mod restore_user;
pub mod update_user_role;
pub mod suspend_user;
pub mod get_webhook;
pub mod delete_webhook;
pub mod update_webhook;
pub mod rotate_webhook_secret;
pub mod test_webhook;

// Internal dependencies
use crate::config::Config;

// External dependencies
use log::debug;
use agenterra_rmcp::{
    handler::server::tool::Parameters, model::*, service::*, tool, Error as McpError,
    ServerHandler,
};

#[derive(Clone)]
pub struct McpServer {
    tool_router: agenterra_rmcp::handler::server::router::tool::ToolRouter<McpServer>,
    config: Config,
}

impl McpServer {
    /// Create a new MCP server instance with default configuration
    pub fn new(config: Config) -> Self {
        Self {
            tool_router: Self::tool_router(),
            config,
        }
    }
}

#[agenterra_rmcp::tool_router]
impl McpServer {
    /// Returns MCP server status for Inspector/health validation
    #[tool(description = "Returns MCP server status for Inspector/health validation")]
    pub async fn ping(&self) -> Result<CallToolResult, McpError> {
        Ok(CallToolResult::success(vec![Content::text(
            "The MCP server is alive!",
        )]))
    }
    /// MCP API `/accept_device_invite` endpoint handler
    #[tool(description = r#"Accept a device invite - Accepts the invitation to share a device into the requesting user's tailnet. Note that device invites cannot be accepted using an API access token generated from an OAuth client as the shared device is scoped to a user. - DeviceInvites"#)]
    pub async fn accept_device_invite(
        &self,
        Parameters(params): Parameters<accept_device_invite::AcceptDeviceInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        accept_device_invite::accept_device_invite_handler(&self.config, &params).await
    }
    /// MCP API `/get_device_invite` endpoint handler
    #[tool(description = r#"Get a device invite - Retrieve a specific device invite. OAuth Scope: `device_invites:read`. - DeviceInvites"#)]
    pub async fn get_device_invite(
        &self,
        Parameters(params): Parameters<get_device_invite::GetDeviceInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        get_device_invite::get_device_invite_handler(&self.config, &params).await
    }
    /// MCP API `/delete_device_invite` endpoint handler
    #[tool(description = r#"Delete a device invite - Delete a specific device invite. OAuth Scope: `device_invites`. - DeviceInvites"#)]
    pub async fn delete_device_invite(
        &self,
        Parameters(params): Parameters<delete_device_invite::DeleteDeviceInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_device_invite::delete_device_invite_handler(&self.config, &params).await
    }
    /// MCP API `/resend_device_invite` endpoint handler
    #[tool(description = r#"Resend a device invite - Resend a device invite by email. You can only use this if the specified invite was originally created with an email specified. Refer to &#91;creating device invites for a device&#93;(#tag/deviceinvites/post/device/&#123;deviceId&#125;/device-invites). Note: Invite resends are rate limited to one per minute. Note that device invites cannot be resent using an API access token generated from an OAuth client as the shared device is scoped to a user. - DeviceInvites"#)]
    pub async fn resend_device_invite(
        &self,
        Parameters(params): Parameters<resend_device_invite::ResendDeviceInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        resend_device_invite::resend_device_invite_handler(&self.config, &params).await
    }
    /// MCP API `/get_device` endpoint handler
    #[tool(description = r#"Get a device - Retrieve the details for the specified device. OAuth Scope: `devices:core:read`. - Devices"#)]
    pub async fn get_device(
        &self,
        Parameters(params): Parameters<get_device::GetDeviceParams>,
    ) -> Result<CallToolResult, McpError> {
        get_device::get_device_handler(&self.config, &params).await
    }
    /// MCP API `/delete_device` endpoint handler
    #[tool(description = r#"Delete a device - Deletes the device from its tailnet. The device must belong to the requesting user's tailnet. Deleting devices shared with the tailnet is not supported. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn delete_device(
        &self,
        Parameters(params): Parameters<delete_device::DeleteDeviceParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_device::delete_device_handler(&self.config, &params).await
    }
    /// MCP API `/get_device_posture_attributes` endpoint handler
    #[tool(description = r#"Get device posture attributes - Retrieve all posture attributes for the specified device. This returns a JSON object of all the key-value pairs of posture attributes for the device. OAuth Scope: `devices:posture_attributes:read`. - Devices"#)]
    pub async fn get_device_posture_attributes(
        &self,
        Parameters(params): Parameters<get_device_posture_attributes::GetDevicePostureAttributesParams>,
    ) -> Result<CallToolResult, McpError> {
        get_device_posture_attributes::get_device_posture_attributes_handler(&self.config, &params).await
    }
    /// MCP API `/set_custom_device_posture_attributes` endpoint handler
    #[tool(description = r#"Set custom device posture attributes - Create or update a custom posture attribute on the specified device. User-managed attributes must be in the custom namespace, which is indicated by prefixing the attribute key with `custom:`. Custom device posture attributes are available for the Personal and Enterprise plans. OAuth Scope: `devices:posture_attributes`. - Devices"#)]
    pub async fn set_custom_device_posture_attributes(
        &self,
        Parameters(params): Parameters<set_custom_device_posture_attributes::SetCustomDevicePostureAttributesParams>,
    ) -> Result<CallToolResult, McpError> {
        set_custom_device_posture_attributes::set_custom_device_posture_attributes_handler(&self.config, &params).await
    }
    /// MCP API `/delete_custom_device_posture_attributes` endpoint handler
    #[tool(description = r#"Delete custom device posture attributes - Delete a posture attribute from the specified device. This is only applicable to user-managed posture attributes in the custom namespace, which is indicated by prefixing the attribute key with `custom:`. OAuth Scope: `devices:posture_attributes`. - Devices"#)]
    pub async fn delete_custom_device_posture_attributes(
        &self,
        Parameters(params): Parameters<delete_custom_device_posture_attributes::DeleteCustomDevicePostureAttributesParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_custom_device_posture_attributes::delete_custom_device_posture_attributes_handler(&self.config, &params).await
    }
    /// MCP API `/authorize_device` endpoint handler
    #[tool(description = r#"Authorize device - This call marks a device as authorized or revokes its authorization for tailnets where device authorization is required, according to the authorized field in the payload. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn authorize_device(
        &self,
        Parameters(params): Parameters<authorize_device::AuthorizeDeviceParams>,
    ) -> Result<CallToolResult, McpError> {
        authorize_device::authorize_device_handler(&self.config, &params).await
    }
    /// MCP API `/list_device_invites` endpoint handler
    #[tool(description = r#"List device invites - List all share invites for a device. OAuth Scope: `device_invites:read`. - DeviceInvites"#)]
    pub async fn list_device_invites(
        &self,
        Parameters(params): Parameters<list_device_invites::ListDeviceInvitesParams>,
    ) -> Result<CallToolResult, McpError> {
        list_device_invites::list_device_invites_handler(&self.config, &params).await
    }
    /// MCP API `/create_device_invites` endpoint handler
    #[tool(description = r#"Create device invites - Create new share invites for a device. Note that device invites cannot be created using an API access token generated from an OAuth client as the shared device is scoped to a user. - DeviceInvites"#)]
    pub async fn create_device_invites(
        &self,
        Parameters(params): Parameters<create_device_invites::CreateDeviceInvitesParams>,
    ) -> Result<CallToolResult, McpError> {
        create_device_invites::create_device_invites_handler(&self.config, &params).await
    }
    /// MCP API `/expire_device_key` endpoint handler
    #[tool(description = r#"Expire a device's key - Mark a device's node key as expired. This will require the device to re-authenticate in order to connect to the tailnet. The device must belong to the requesting user's tailnet. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn expire_device_key(
        &self,
        Parameters(params): Parameters<expire_device_key::ExpireDeviceKeyParams>,
    ) -> Result<CallToolResult, McpError> {
        expire_device_key::expire_device_key_handler(&self.config, &params).await
    }
    /// MCP API `/set_device_ip` endpoint handler
    #[tool(description = r#"Set device IPv4 address - When a device is added to a tailnet, its Tailscale IPv4 address is set at random either from the CGNAT range, or a subset of the CGNAT range specified by an &#91;ip pool&#93;(https://tailscale.com/kb/1304/ip-pool). This endpoint can be used to replace the existing IPv4 address with a specific value. This action will break any existing connections to this machine. You will need to reconnect to this machine using the new IP address. You may also need to flush your DNS cache. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn set_device_ip(
        &self,
        Parameters(params): Parameters<set_device_ip::SetDeviceIpParams>,
    ) -> Result<CallToolResult, McpError> {
        set_device_ip::set_device_ip_handler(&self.config, &params).await
    }
    /// MCP API `/update_device_key` endpoint handler
    #[tool(description = r#"Update device key - When a device is added to a tailnet, its key expiry is set according to the tailnet's key expiry setting. If the key is not refreshed and expires, the device can no longer communicate with other devices in the tailnet. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn update_device_key(
        &self,
        Parameters(params): Parameters<update_device_key::UpdateDeviceKeyParams>,
    ) -> Result<CallToolResult, McpError> {
        update_device_key::update_device_key_handler(&self.config, &params).await
    }
    /// MCP API `/set_device_name` endpoint handler
    #[tool(description = r#"Set device name - When a device is added to a tailnet, its Tailscale &#91;device name&#93;(https://tailscale.com/kb/1098/machine-names) (also sometimes referred to as machine name) is generated from its OS hostname. The device name is the canonical name for the device on your tailnet. Device name changes immediately get propogated through your tailnet, so be aware that any existing &#91;Magic DNS&#93;(https://tailscale.com/kb/1081/magicdns) URLs using the old name will no longer work. OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn set_device_name(
        &self,
        Parameters(params): Parameters<set_device_name::SetDeviceNameParams>,
    ) -> Result<CallToolResult, McpError> {
        set_device_name::set_device_name_handler(&self.config, &params).await
    }
    /// MCP API `/list_device_routes` endpoint handler
    #[tool(description = r#"List device routes - Retrieve the list of subnet routes that a device is advertising, as well as those that are enabled for it. Routes must be both advertised and enabled for a device to act as a subnet router or exit node. If a device has advertised routes, they are not exposed to traffic until they are enabled. Conversely, if routes are enabled before they are advertised, they are not available for routing until the device in question has advertised them. Learn more about &#91;subnet routers&#93;(/kb/1019/subnets) and &#91;exit nodes&#93;(/kb/1103/exit-nodes). OAuth Scope: `devices:routes:read`. - Devices"#)]
    pub async fn list_device_routes(
        &self,
        Parameters(params): Parameters<list_device_routes::ListDeviceRoutesParams>,
    ) -> Result<CallToolResult, McpError> {
        list_device_routes::list_device_routes_handler(&self.config, &params).await
    }
    /// MCP API `/set_device_routes` endpoint handler
    #[tool(description = r#"Set device routes - Set a device's enabled subnet routes by replacing the existing list of subnet routes with the supplied parameters. &#91;Advertised routes&#93;(/kb/1019/subnets#advertise-subnet-routes) cannot be set through the API, since they must be set directly on the device. Routes must be both advertised and enabled for a device to act as a subnet router or exit node. If a device has advertised routes, they are not exposed to traffic until they are enabled. Conversely, if routes are enabled before they are advertised, they are not available for routing until the device in question has advertised them. Learn more about &#91;subnet routers&#93;(/kb/1019/subnets) and &#91;exit nodes&#93;(/kb/1103/exit-nodes). OAuth Scope: `devices:routes`. - Devices"#)]
    pub async fn set_device_routes(
        &self,
        Parameters(params): Parameters<set_device_routes::SetDeviceRoutesParams>,
    ) -> Result<CallToolResult, McpError> {
        set_device_routes::set_device_routes_handler(&self.config, &params).await
    }
    /// MCP API `/set_device_tags` endpoint handler
    #[tool(description = r#"Set device tags - Tags let you assign an identity to a device that is separate from human users, and use that identity as part of an ACL to restrict access. Tags are similar to role accounts, but more flexible. Tags are created in the tailnet policy file by defining the tag and an owner of the tag. Once a device is tagged, the tag is the owner of that device. A single node can have multiple tags assigned. Consult the policy file for your tailnet in the &#91;admin console&#93;(https://login.tailscale.com/admin/acls) for the list of tags that have been created for your tailnet. Learn more about &#91;tags&#93;(https://tailscale.com/kb/1068/). OAuth Scope: `devices:core`. - Devices"#)]
    pub async fn set_device_tags(
        &self,
        Parameters(params): Parameters<set_device_tags::SetDeviceTagsParams>,
    ) -> Result<CallToolResult, McpError> {
        set_device_tags::set_device_tags_handler(&self.config, &params).await
    }
    /// MCP API `/get_posture_integration` endpoint handler
    #[tool(description = r#"Get a posture integration - Gets the posture integration identified by `&#123;id&#125;`. OAuth Scope: `feature_settings:read`. - DevicePosture"#)]
    pub async fn get_posture_integration(
        &self,
        Parameters(params): Parameters<get_posture_integration::GetPostureIntegrationParams>,
    ) -> Result<CallToolResult, McpError> {
        get_posture_integration::get_posture_integration_handler(&self.config, &params).await
    }
    /// MCP API `/delete_posture_integration` endpoint handler
    #[tool(description = r#"Delete a posture integration - Delete a specific posture integration. OAuth Scope: `feature_settings`. - DevicePosture"#)]
    pub async fn delete_posture_integration(
        &self,
        Parameters(params): Parameters<delete_posture_integration::DeletePostureIntegrationParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_posture_integration::delete_posture_integration_handler(&self.config, &params).await
    }
    /// MCP API `/update_posture_integration` endpoint handler
    #[tool(description = r#"Update a posture integration - Updates the posture integration identified by `&#123;id&#125;`. You may omit the `clientSecret` from your request to retain the previously configured `clientSecret`. OAuth Scope: `feature_settings`. - DevicePosture"#)]
    pub async fn update_posture_integration(
        &self,
        Parameters(params): Parameters<update_posture_integration::UpdatePostureIntegrationParams>,
    ) -> Result<CallToolResult, McpError> {
        update_posture_integration::update_posture_integration_handler(&self.config, &params).await
    }
    /// MCP API `/get_policy_file` endpoint handler
    #[tool(description = r#"Get policy file - Retrieves the current policy file for the given tailnet; this includes the ACL along with the rules and tests that have been defined. This method can return the policy file as JSON or HuJSON, depending on the Accept header. The response also includes an `ETag` header, which can be optionally included when &#91;setting the policy file&#93;(#tag/policyfile/post/tailnet/&#123;tailnet&#125;/acl) to avoid missed updates. Learn more about &#91;policy file ACL syntax&#93;(https://tailscale.com/kb/1337/acl-syntax). OAuth Scope: `policy_file:read`. - PolicyFile"#)]
    pub async fn get_policy_file(
        &self,
        Parameters(params): Parameters<get_policy_file::GetPolicyFileParams>,
    ) -> Result<CallToolResult, McpError> {
        get_policy_file::get_policy_file_handler(&self.config, &params).await
    }
    /// MCP API `/set_policy_file` endpoint handler
    #[tool(description = r#"Set policy file - Sets the ACL for the given tailnet. HuJSON and JSON are both accepted inputs. An `If-Match` header can be set to avoid missed updates. On success, returns the updated ACL in JSON or HuJSON according to the `Accept` header. Otherwise, errors are returned for incorrectly defined ACLs, ACLs with failing tests on attempted updates, and mismatched `If-Match` header and `ETag`. Learn more about &#91;policy file ACL syntax&#93;(https://tailscale.com/kb/1337/acl-syntax). OAuth Scope: `policy_file`. - PolicyFile"#)]
    pub async fn set_policy_file(
        &self,
        Parameters(params): Parameters<set_policy_file::SetPolicyFileParams>,
    ) -> Result<CallToolResult, McpError> {
        set_policy_file::set_policy_file_handler(&self.config, &params).await
    }
    /// MCP API `/preview_rule_matches` endpoint handler
    #[tool(description = r#"Preview rule matches - When given a user or IP port to match against, returns the tailnet policy rules that apply to that resource, without saving the policy file to the server. - PolicyFile"#)]
    pub async fn preview_rule_matches(
        &self,
        Parameters(params): Parameters<preview_rule_matches::PreviewRuleMatchesParams>,
    ) -> Result<CallToolResult, McpError> {
        preview_rule_matches::preview_rule_matches_handler(&self.config, &params).await
    }
    /// MCP API `/validate_and_test_policy_file` endpoint handler
    #[tool(description = r#"Validate and test policy file - This endpoint works in one of two modes, neither of which modifies your current tailnet policy file: -Run ACL tests: When the request body contains ACL tests as a JSON array, Tailscale runs ACL tests against the tailnet's current policy file. Learn more about &#91;ACL tests&#93;(https://tailscale.com/kb/1337/acl-syntax#tests). -Validate a new policy file: When the request body is a JSON object, Tailscale interprets the body as a hypothetical new tailnet policy file with new ACLs, including any new rules and tests. It validates that the policy file is parsable and runs tests to validate the existing rules. In either case, this method does not modify the tailnet policy file in any way. OAuth Scope: `policy_file:read`. - PolicyFile"#)]
    pub async fn validate_and_test_policy_file(
        &self,
        Parameters(params): Parameters<validate_and_test_policy_file::ValidateAndTestPolicyFileParams>,
    ) -> Result<CallToolResult, McpError> {
        validate_and_test_policy_file::validate_and_test_policy_file_handler(&self.config, &params).await
    }
    /// MCP API `/get_aws_external_id` endpoint handler
    #[tool(description = r#"Create or get AWS external id - Get an AWS external id to use for streaming tailnet logs to S3 using role-based authentication, creating a new one for this tailnet when necessary. OAuth Scope: `log_streaming`. - Logging"#)]
    pub async fn get_aws_external_id(
        &self,
        Parameters(params): Parameters<get_aws_external_id::GetAwsExternalIdParams>,
    ) -> Result<CallToolResult, McpError> {
        get_aws_external_id::get_aws_external_id_handler(&self.config, &params).await
    }
    /// MCP API `/validate_aws_external_id` endpoint handler
    #[tool(description = r#"Validate external ID integration with IAM role trust policy - Validate that Tailscale can assume your IAM role with (and only with) this external ID. OAuth Scope: `log_streaming`. - Logging"#)]
    pub async fn validate_aws_external_id(
        &self,
        Parameters(params): Parameters<validate_aws_external_id::ValidateAwsExternalIdParams>,
    ) -> Result<CallToolResult, McpError> {
        validate_aws_external_id::validate_aws_external_id_handler(&self.config, &params).await
    }
    /// MCP API `/get_contacts` endpoint handler
    #[tool(description = r#"Get contacts - Retrieve the tailnet's current contacts. OAuth Scope: `account_settings:read`. - Contacts"#)]
    pub async fn get_contacts(
        &self,
        Parameters(params): Parameters<get_contacts::GetContactsParams>,
    ) -> Result<CallToolResult, McpError> {
        get_contacts::get_contacts_handler(&self.config, &params).await
    }
    /// MCP API `/update_contact` endpoint handler
    #[tool(description = r#"Update contact - Update the preferences for this type of contact. If the email address has changed, the system will send a verification email to confirm the change. OAuth Scope: `account_settings`. - Contacts"#)]
    pub async fn update_contact(
        &self,
        Parameters(params): Parameters<update_contact::UpdateContactParams>,
    ) -> Result<CallToolResult, McpError> {
        update_contact::update_contact_handler(&self.config, &params).await
    }
    /// MCP API `/resend_contact_verification_email` endpoint handler
    #[tool(description = r#"Resend verification email - Resends the verification email for this contact, if and only if verification is still pending. OAuth Scope: `account_settings`. - Contacts"#)]
    pub async fn resend_contact_verification_email(
        &self,
        Parameters(params): Parameters<resend_contact_verification_email::ResendContactVerificationEmailParams>,
    ) -> Result<CallToolResult, McpError> {
        resend_contact_verification_email::resend_contact_verification_email_handler(&self.config, &params).await
    }
    /// MCP API `/list_tailnet_devices` endpoint handler
    #[tool(description = r#"List tailnet devices - Lists the devices in a tailnet. OAuth Scope: `devices:core:read`. - Devices"#)]
    pub async fn list_tailnet_devices(
        &self,
        Parameters(params): Parameters<list_tailnet_devices::ListTailnetDevicesParams>,
    ) -> Result<CallToolResult, McpError> {
        list_tailnet_devices::list_tailnet_devices_handler(&self.config, &params).await
    }
    /// MCP API `/list_dns_nameservers` endpoint handler
    #[tool(description = r#"List DNS nameservers - Lists the global DNS nameservers for a tailnet. - DNS"#)]
    pub async fn list_dns_nameservers(
        &self,
        Parameters(params): Parameters<list_dns_nameservers::ListDnsNameserversParams>,
    ) -> Result<CallToolResult, McpError> {
        list_dns_nameservers::list_dns_nameservers_handler(&self.config, &params).await
    }
    /// MCP API `/set_dns_nameservers` endpoint handler
    #[tool(description = r#"Set DNS nameservers - Replaces the list of global DNS nameservers for the given tailnet with the list supplied in the request. Note that changing the list of DNS nameservers may also affect the status of MagicDNS (if MagicDNS is on; learn about &#91;MagicDNS&#93;(https://tailscale.com/kb/1081)). If all nameservers have been removed, MagicDNS will be automatically disabled (until explicitly turned back on by the user). - DNS"#)]
    pub async fn set_dns_nameservers(
        &self,
        Parameters(params): Parameters<set_dns_nameservers::SetDnsNameserversParams>,
    ) -> Result<CallToolResult, McpError> {
        set_dns_nameservers::set_dns_nameservers_handler(&self.config, &params).await
    }
    /// MCP API `/get_dns_preferences` endpoint handler
    #[tool(description = r#"Get DNS preferences - Retrieves the DNS preferences that are currently set for the given tailnet. - DNS"#)]
    pub async fn get_dns_preferences(
        &self,
        Parameters(params): Parameters<get_dns_preferences::GetDnsPreferencesParams>,
    ) -> Result<CallToolResult, McpError> {
        get_dns_preferences::get_dns_preferences_handler(&self.config, &params).await
    }
    /// MCP API `/set_dns_preferences` endpoint handler
    #[tool(description = r#"Set DNS preferences - Set the DNS preferences for a tailnet; specifically, the MagicDNS setting. Note that MagicDNS is dependent on DNS servers. Learn about &#91;MagicDNS&#93;(https://tailscale.com/kb/1081). If there is at least one DNS server, then MagicDNS can be enabled. Otherwise, it returns an error. Note that removing all nameservers will turn off MagicDNS. To reenable it, nameservers must be added back, and MagicDNS must be explicitly turned on. - DNS"#)]
    pub async fn set_dns_preferences(
        &self,
        Parameters(params): Parameters<set_dns_preferences::SetDnsPreferencesParams>,
    ) -> Result<CallToolResult, McpError> {
        set_dns_preferences::set_dns_preferences_handler(&self.config, &params).await
    }
    /// MCP API `/list_dns_search_paths` endpoint handler
    #[tool(description = r#"List DNS search paths - Retrieves the list of search paths, also referred to as *search domains*, that is currently set for the given tailnet. - DNS"#)]
    pub async fn list_dns_search_paths(
        &self,
        Parameters(params): Parameters<list_dns_search_paths::ListDnsSearchPathsParams>,
    ) -> Result<CallToolResult, McpError> {
        list_dns_search_paths::list_dns_search_paths_handler(&self.config, &params).await
    }
    /// MCP API `/set_dns_search_paths` endpoint handler
    #[tool(description = r#"Set DNS search paths - Replaces the list of search paths for the given tailnet. - DNS"#)]
    pub async fn set_dns_search_paths(
        &self,
        Parameters(params): Parameters<set_dns_search_paths::SetDnsSearchPathsParams>,
    ) -> Result<CallToolResult, McpError> {
        set_dns_search_paths::set_dns_search_paths_handler(&self.config, &params).await
    }
    /// MCP API `/get_split_dns` endpoint handler
    #[tool(description = r#"Get split DNS - Retrieves the split DNS settings, which is a map from domains to lists of nameservers, that is currently set for the given tailnet. - DNS"#)]
    pub async fn get_split_dns(
        &self,
        Parameters(params): Parameters<get_split_dns::GetSplitDnsParams>,
    ) -> Result<CallToolResult, McpError> {
        get_split_dns::get_split_dns_handler(&self.config, &params).await
    }
    /// MCP API `/set_split_dns` endpoint handler
    #[tool(description = r#"Set split DNS - Replaces the split DNS settings for a given tailnet. Setting the value of a mapping to `null` clears the nameservers for that domain. Sending an empty object clears nameservers for all domains. - DNS"#)]
    pub async fn set_split_dns(
        &self,
        Parameters(params): Parameters<set_split_dns::SetSplitDnsParams>,
    ) -> Result<CallToolResult, McpError> {
        set_split_dns::set_split_dns_handler(&self.config, &params).await
    }
    /// MCP API `/update_split_dns` endpoint handler
    #[tool(description = r#"Update split DNS - Performs partial updates of the split DNS settings for a given tailnet. Only domains specified in the request map will be modified. Setting the value of a mapping to `null` clears the nameservers for that domain. - DNS"#)]
    pub async fn update_split_dns(
        &self,
        Parameters(params): Parameters<update_split_dns::UpdateSplitDnsParams>,
    ) -> Result<CallToolResult, McpError> {
        update_split_dns::update_split_dns_handler(&self.config, &params).await
    }
    /// MCP API `/list_tailnet_keys` endpoint handler
    #[tool(description = r#"List tailnet keys - Returns a list of active auth keys, API access tokens and OAuth clients. If the parameter &#123;all&#125; was not specified, the set of keys returned depends on the access token used to make the request: -If the API call is made with a user-owned API access token, this returns only the keys owned by that user. -If the API call is made with an access token derived from an OAuth client, this returns all OAuth clients for the tailnet. OAuth Scope: `api_access_tokens:read` grants access to personal API access tokens. OAuth Scope: `auth_keys:read` grants access to machine auth keys. OAuth Scope: `oauth_keys:read` grants access to OAuth clients and OAuth tokens. - Keys"#)]
    pub async fn list_tailnet_keys(
        &self,
        Parameters(params): Parameters<list_tailnet_keys::ListTailnetKeysParams>,
    ) -> Result<CallToolResult, McpError> {
        list_tailnet_keys::list_tailnet_keys_handler(&self.config, &params).await
    }
    /// MCP API `/create_auth_key` endpoint handler
    #[tool(description = r#"Create an auth key or OAuth client - Creates a new &#91;auth key&#93;(https://tailscale.com/kb/1085/) or &#91;OAuth client&#93;(https://tailscale.com/kb/1215/) in the specified tailnet. The key will be associated with the user who owns the API access token used to make this call, or, if the call is made with an access token derived from an OAuth client, the key will be owned by the tailnet. Returns a JSON object with the generated key. The key should be recorded and kept safe and secure because it wields the capabilities or scopes specified in the request. The identity of the key is embedded in the key itself and can be used to perform operations on the key (e.g., revoking it or retrieving information about it). The full key can no longer be retrieved after the initial response. OAuth Scope: `auth_keys` grants access to create machine auth keys. OAuth Scope: `oauth_keys` grants access to create OAuth clients. - Keys"#)]
    pub async fn create_auth_key(
        &self,
        Parameters(params): Parameters<create_auth_key::CreateAuthKeyParams>,
    ) -> Result<CallToolResult, McpError> {
        create_auth_key::create_auth_key_handler(&self.config, &params).await
    }
    /// MCP API `/get_key` endpoint handler
    #[tool(description = r#"Get key - Returns a JSON object with information about a specific api access token, OAuth client or auth key, such as its creation and expiration dates and its capabilities. OAuth Scope: `api_access_tokens:read` grants access to personal API access tokens. OAuth Scope: `auth_keys:read` grants access to machine auth keys. OAuth Scope: `oauth_keys:read` grants access to OAuth clients and OAuth tokens. - Keys"#)]
    pub async fn get_key(
        &self,
        Parameters(params): Parameters<get_key::GetKeyParams>,
    ) -> Result<CallToolResult, McpError> {
        get_key::get_key_handler(&self.config, &params).await
    }
    /// MCP API `/delete_key` endpoint handler
    #[tool(description = r#"Delete key - Deletes a specific api access token or auth key. OAuth Scope: `api_access_tokens` grants access to personal API access tokens. OAuth Scope: `auth_keys` grants access to machine auth keys. OAuth Scope: `oauth_keys` grants access to OAuth clients and OAuth tokens. - Keys"#)]
    pub async fn delete_key(
        &self,
        Parameters(params): Parameters<delete_key::DeleteKeyParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_key::delete_key_handler(&self.config, &params).await
    }
    /// MCP API `/list_configuration_audit_logs` endpoint handler
    #[tool(description = r#"List configuration audit logs - List all configuration audit logs for a tailnet. OAuth Scope: `logs:configuration:read`. - Logging"#)]
    pub async fn list_configuration_audit_logs(
        &self,
        Parameters(params): Parameters<list_configuration_audit_logs::ListConfigurationAuditLogsParams>,
    ) -> Result<CallToolResult, McpError> {
        list_configuration_audit_logs::list_configuration_audit_logs_handler(&self.config, &params).await
    }
    /// MCP API `/list_network_flow_logs` endpoint handler
    #[tool(description = r#"List network flow logs - List all network flow logs for a tailnet. OAuth Scope: `logs:network:read`. - Logging"#)]
    pub async fn list_network_flow_logs(
        &self,
        Parameters(params): Parameters<list_network_flow_logs::ListNetworkFlowLogsParams>,
    ) -> Result<CallToolResult, McpError> {
        list_network_flow_logs::list_network_flow_logs_handler(&self.config, &params).await
    }
    /// MCP API `/get_log_streaming_configuration` endpoint handler
    #[tool(description = r#"Get log streaming configuration - Retrieve the log streaming configuration for the provided log type. OAuth Scope: `log_streaming:read`. - Logging"#)]
    pub async fn get_log_streaming_configuration(
        &self,
        Parameters(params): Parameters<get_log_streaming_configuration::GetLogStreamingConfigurationParams>,
    ) -> Result<CallToolResult, McpError> {
        get_log_streaming_configuration::get_log_streaming_configuration_handler(&self.config, &params).await
    }
    /// MCP API `/set_log_streaming_configuration` endpoint handler
    #[tool(description = r#"Set log streaming configuration - Set the log streaming configuration for the provided log type. OAuth Scope: `log_streaming`. `device_invites` and `policy_file` are also required if streaming to a &#91;private endpoint&#93;(https://tailscale.com/kb/1255/log-streaming#private-endpoints). - Logging"#)]
    pub async fn set_log_streaming_configuration(
        &self,
        Parameters(params): Parameters<set_log_streaming_configuration::SetLogStreamingConfigurationParams>,
    ) -> Result<CallToolResult, McpError> {
        set_log_streaming_configuration::set_log_streaming_configuration_handler(&self.config, &params).await
    }
    /// MCP API `/disable_log_streaming` endpoint handler
    #[tool(description = r#"Disable log streaming - Delete the log streaming configuration for the provided log type. OAuth Scope: `log_streaming`. - Logging"#)]
    pub async fn disable_log_streaming(
        &self,
        Parameters(params): Parameters<disable_log_streaming::DisableLogStreamingParams>,
    ) -> Result<CallToolResult, McpError> {
        disable_log_streaming::disable_log_streaming_handler(&self.config, &params).await
    }
    /// MCP API `/get_log_streaming_status` endpoint handler
    #[tool(description = r#"Get log streaming status - Retrieve the log streaming status for the provided log type. OAuth Scope: `log_streaming:read`. - Logging"#)]
    pub async fn get_log_streaming_status(
        &self,
        Parameters(params): Parameters<get_log_streaming_status::GetLogStreamingStatusParams>,
    ) -> Result<CallToolResult, McpError> {
        get_log_streaming_status::get_log_streaming_status_handler(&self.config, &params).await
    }
    /// MCP API `/get_posture_integrations` endpoint handler
    #[tool(description = r#"List all posture integrations - List all of the posture integrations for a tailnet. OAuth Scope: `feature_settings:read`. - DevicePosture"#)]
    pub async fn get_posture_integrations(
        &self,
        Parameters(params): Parameters<get_posture_integrations::GetPostureIntegrationsParams>,
    ) -> Result<CallToolResult, McpError> {
        get_posture_integrations::get_posture_integrations_handler(&self.config, &params).await
    }
    /// MCP API `/create_posture_integration` endpoint handler
    #[tool(description = r#"Create a posture integration - Create a posture integration, returning the resulting &#91;PostureIntegration&#93;(#model/postureintegration). Must include `provider` and `clientSecret`. Currently, only one integration for each provider is supported. OAuth Scope: `feature_settings`. - DevicePosture"#)]
    pub async fn create_posture_integration(
        &self,
        Parameters(params): Parameters<create_posture_integration::CreatePostureIntegrationParams>,
    ) -> Result<CallToolResult, McpError> {
        create_posture_integration::create_posture_integration_handler(&self.config, &params).await
    }
    /// MCP API `/get_tailnet_settings` endpoint handler
    #[tool(description = r#"Get tailnet settings - Retrieve the settings for a specific tailnet. OAuth Scope: `feature_settings:read`-required to view all settings except those governed by the below scopes. OAuth Scope: `logs:network:read`-required to view the `networkFlowLoggingOn` setting. OAuth Scope: `policy_file:read`-required to view the `aclsExternallyManagedOn` & `aclsExternalLink` settings. - TailnetSettings"#)]
    pub async fn get_tailnet_settings(
        &self,
        Parameters(params): Parameters<get_tailnet_settings::GetTailnetSettingsParams>,
    ) -> Result<CallToolResult, McpError> {
        get_tailnet_settings::get_tailnet_settings_handler(&self.config, &params).await
    }
    /// MCP API `/update_tailnet_settings` endpoint handler
    #[tool(description = r#"Update tailnet settings - Update the settings for a specific tailnet. OAuth Scope: `feature_settings`-required to update all settings except those governed by the below scopes. OAuth Scope: `logs:network`-required to update the `networkFlowLoggingOn` setting. OAuth Scope: `policy_file`-required to update the `aclsExternallyManagedOn` & `aclsExternalLink` settings. - TailnetSettings"#)]
    pub async fn update_tailnet_settings(
        &self,
        Parameters(params): Parameters<update_tailnet_settings::UpdateTailnetSettingsParams>,
    ) -> Result<CallToolResult, McpError> {
        update_tailnet_settings::update_tailnet_settings_handler(&self.config, &params).await
    }
    /// MCP API `/list_user_invites` endpoint handler
    #[tool(description = r#"List user invites - List all open (not yet accepted) user invites to the tailnet. - UserInvites"#)]
    pub async fn list_user_invites(
        &self,
        Parameters(params): Parameters<list_user_invites::ListUserInvitesParams>,
    ) -> Result<CallToolResult, McpError> {
        list_user_invites::list_user_invites_handler(&self.config, &params).await
    }
    /// MCP API `/create_user_invites` endpoint handler
    #[tool(description = r#"Create user invites - Create, and optionally email out, new user invites to join the tailnet. > ⓘ Only permitted for user-owned keys, because invites require an inviting user. - UserInvites"#)]
    pub async fn create_user_invites(
        &self,
        Parameters(params): Parameters<create_user_invites::CreateUserInvitesParams>,
    ) -> Result<CallToolResult, McpError> {
        create_user_invites::create_user_invites_handler(&self.config, &params).await
    }
    /// MCP API `/list_users` endpoint handler
    #[tool(description = r#"List users - List all users of a tailnet. OAuth Scope: `users:read`. - Users"#)]
    pub async fn list_users(
        &self,
        Parameters(params): Parameters<list_users::ListUsersParams>,
    ) -> Result<CallToolResult, McpError> {
        list_users::list_users_handler(&self.config, &params).await
    }
    /// MCP API `/list_webhooks` endpoint handler
    #[tool(description = r#"List webhooks - List all webhooks for a tailnet. OAuth Scope: `webhooks:read`. - Webhooks"#)]
    pub async fn list_webhooks(
        &self,
        Parameters(params): Parameters<list_webhooks::ListWebhooksParams>,
    ) -> Result<CallToolResult, McpError> {
        list_webhooks::list_webhooks_handler(&self.config, &params).await
    }
    /// MCP API `/create_webhook` endpoint handler
    #[tool(description = r#"Create a webhook - Create a webhook within a tailnet. OAuth Scope: `webhooks`. - Webhooks"#)]
    pub async fn create_webhook(
        &self,
        Parameters(params): Parameters<create_webhook::CreateWebhookParams>,
    ) -> Result<CallToolResult, McpError> {
        create_webhook::create_webhook_handler(&self.config, &params).await
    }
    /// MCP API `/get_user_invite` endpoint handler
    #[tool(description = r#"Get a user invite - Retrieve a specific user invite. - UserInvites"#)]
    pub async fn get_user_invite(
        &self,
        Parameters(params): Parameters<get_user_invite::GetUserInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        get_user_invite::get_user_invite_handler(&self.config, &params).await
    }
    /// MCP API `/delete_user_invite` endpoint handler
    #[tool(description = r#"Delete a user invite - Deletes a specific user invite. > ⓘ Only permitted for user-owned keys, because invites require an inviting user. - UserInvites"#)]
    pub async fn delete_user_invite(
        &self,
        Parameters(params): Parameters<delete_user_invite::DeleteUserInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_user_invite::delete_user_invite_handler(&self.config, &params).await
    }
    /// MCP API `/resend_user_invite` endpoint handler
    #[tool(description = r#"Resend a user invite - Resend a user invite by email. You can only use this if the specified invite was originally created with an email specified. Refer to &#91;creating user invites for a tailnet&#93;(#tag/userinvites/post/tailnet/&#123;tailnet&#125;/user-invites). Note: Invite resends are rate limited to one per minute. > ⓘ Only permitted for user-owned keys, because invites require an inviting user. - UserInvites"#)]
    pub async fn resend_user_invite(
        &self,
        Parameters(params): Parameters<resend_user_invite::ResendUserInviteParams>,
    ) -> Result<CallToolResult, McpError> {
        resend_user_invite::resend_user_invite_handler(&self.config, &params).await
    }
    /// MCP API `/get_user` endpoint handler
    #[tool(description = r#"Get a user - Retrieve details about the specified user. OAuth Scope: `users:read`. - Users"#)]
    pub async fn get_user(
        &self,
        Parameters(params): Parameters<get_user::GetUserParams>,
    ) -> Result<CallToolResult, McpError> {
        get_user::get_user_handler(&self.config, &params).await
    }
    /// MCP API `/approve_user` endpoint handler
    #[tool(description = r#"Approve a user - Approve a pending user's access to the tailnet. This is a no-op if user approval has not been enabled for the tailnet, or if the user is already approved. User approval can be managed using the &#91;tailnet settings endpoints&#93;(#tag/tailnetsettings). Learn more about &#91;user approval&#93;(/kb/1239/user-approval) and &#91;enabling user approval for your network&#93;(/kb/1239/user-approval#enable-user-approval-for-your-network). OAuth Scope: `users`. > ⓘ User-based access tokens cannot approve their own user. - Users"#)]
    pub async fn approve_user(
        &self,
        Parameters(params): Parameters<approve_user::ApproveUserParams>,
    ) -> Result<CallToolResult, McpError> {
        approve_user::approve_user_handler(&self.config, &params).await
    }
    /// MCP API `/delete_user` endpoint handler
    #[tool(description = r#"Delete a user - > ⓘ This endpoint is available for the &#91;Personal and Enterprise plans&#93;(/pricing). Delete a user from their tailnet. Learn more about &#91;deleting users&#93;(/kb/1145/remove-team-members#deleting-users). OAuth Scope: `users`. > ⓘ User-based access tokens cannot delete their own user. - Users"#)]
    pub async fn delete_user(
        &self,
        Parameters(params): Parameters<delete_user::DeleteUserParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_user::delete_user_handler(&self.config, &params).await
    }
    /// MCP API `/restore_user` endpoint handler
    #[tool(description = r#"Restore a user - > ⓘ This endpoint is available for the &#91;Personal and Enterprise plans&#93;(/pricing). Restores a suspended user's access to their tailnet. Learn more about &#91;restoring users&#93;(/kb/1145/remove-team-members#restoring-users). OAuth Scope: `users`. > ⓘ User-based access tokens cannot restore their own user. - Users"#)]
    pub async fn restore_user(
        &self,
        Parameters(params): Parameters<restore_user::RestoreUserParams>,
    ) -> Result<CallToolResult, McpError> {
        restore_user::restore_user_handler(&self.config, &params).await
    }
    /// MCP API `/update_user_role` endpoint handler
    #[tool(description = r#"Update user role - Update the role for the specified user. Learn more about &#91;user roles&#93;(kb/1138/user-roles). OAuth Scope: `users`. > ⓘ User-based access tokens cannot update their own user's role. - Users"#)]
    pub async fn update_user_role(
        &self,
        Parameters(params): Parameters<update_user_role::UpdateUserRoleParams>,
    ) -> Result<CallToolResult, McpError> {
        update_user_role::update_user_role_handler(&self.config, &params).await
    }
    /// MCP API `/suspend_user` endpoint handler
    #[tool(description = r#"Suspend a user - > ⓘ This endpoint is available for the &#91;Personal and Enterprise plans&#93;(/pricing). Suspends a user from their tailnet. Learn more about &#91;suspending users&#93;(/kb/1145/remove-team-members#suspending-users). OAuth Scope: `users`. > ⓘ User-based access tokens cannot suspend their own user. - Users"#)]
    pub async fn suspend_user(
        &self,
        Parameters(params): Parameters<suspend_user::SuspendUserParams>,
    ) -> Result<CallToolResult, McpError> {
        suspend_user::suspend_user_handler(&self.config, &params).await
    }
    /// MCP API `/get_webhook` endpoint handler
    #[tool(description = r#"Get webhook - Retrieve a specific webhook. OAuth Scope: `webhooks:read`. - Webhooks"#)]
    pub async fn get_webhook(
        &self,
        Parameters(params): Parameters<get_webhook::GetWebhookParams>,
    ) -> Result<CallToolResult, McpError> {
        get_webhook::get_webhook_handler(&self.config, &params).await
    }
    /// MCP API `/delete_webhook` endpoint handler
    #[tool(description = r#"Delete webhook - Delete a specific webhook. OAuth Scope: `webhooks`. - Webhooks"#)]
    pub async fn delete_webhook(
        &self,
        Parameters(params): Parameters<delete_webhook::DeleteWebhookParams>,
    ) -> Result<CallToolResult, McpError> {
        delete_webhook::delete_webhook_handler(&self.config, &params).await
    }
    /// MCP API `/update_webhook` endpoint handler
    #[tool(description = r#"Update webhook - Update a specific webhook. OAuth Scope: `webhooks`. - Webhooks"#)]
    pub async fn update_webhook(
        &self,
        Parameters(params): Parameters<update_webhook::UpdateWebhookParams>,
    ) -> Result<CallToolResult, McpError> {
        update_webhook::update_webhook_handler(&self.config, &params).await
    }
    /// MCP API `/rotate_webhook_secret` endpoint handler
    #[tool(description = r#"Rotate webhook secret - Rotate and generate a new secret for a specific webhook. This secret is used for generating the `Tailscale-Webhook-Signature` header in requests sent to the endpoint URL. Learn more about &#91;verifying webhook event signatures&#93;(/kb/1213/webhooks#verifying-an-event-signature). OAuth Scope: `webhooks`. - Webhooks"#)]
    pub async fn rotate_webhook_secret(
        &self,
        Parameters(params): Parameters<rotate_webhook_secret::RotateWebhookSecretParams>,
    ) -> Result<CallToolResult, McpError> {
        rotate_webhook_secret::rotate_webhook_secret_handler(&self.config, &params).await
    }
    /// MCP API `/test_webhook` endpoint handler
    #[tool(description = r#"Test a webhook - Test a specific webhook by sending out a test event to the endpoint URL. This endpoint queues the event which is sent out asynchronously. If your webhook is configured correctly, within a few seconds your webhook endpoint should receive an event with type of \"test\". OAuth Scope: `webhooks`. - Webhooks"#)]
    pub async fn test_webhook(
        &self,
        Parameters(params): Parameters<test_webhook::TestWebhookParams>,
    ) -> Result<CallToolResult, McpError> {
        test_webhook::test_webhook_handler(&self.config, &params).await
    }
}

#[agenterra_rmcp::tool_handler]
impl ServerHandler for McpServer {
    fn get_info(&self) -> ServerInfo {
        debug!("[MCP] get_info() called - should show tools!");

        // Set up explicit capabilities for tools and resources
        let tools_capability = ToolsCapability {
            list_changed: Some(true),
        };

        let resources_capability = ResourcesCapability {
            list_changed: Some(true),
            ..ResourcesCapability::default()
        };

        let info = ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities {
                experimental: None,
                logging: None,
                completions: None,
                prompts: None,
                resources: Some(resources_capability),
                tools: Some(tools_capability),
            },
            server_info: Implementation::from_build_env(),
            
            instructions: None,
            
        };

        debug!("[MCP] Returning ServerInfo with enabled tools and resources: {:?}", info);
        info
    }

    /// Implements MCP resource enumeration for all schema resources (one per endpoint)
    fn list_resources(
        &self, _request: Option<PaginatedRequestParam>, _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, McpError>> + Send + '_ {
        use agenterra_rmcp::model::{Annotated, RawResource};
        let resources = vec![
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "accept_device_invite"),
                    name: "accept_device_invite".to_string(),
                    description: Some(
                        "JSON schema for the /accept_device_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_device_invite"),
                    name: "get_device_invite".to_string(),
                    description: Some(
                        "JSON schema for the /get_device_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_device_invite"),
                    name: "delete_device_invite".to_string(),
                    description: Some(
                        "JSON schema for the /delete_device_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "resend_device_invite"),
                    name: "resend_device_invite".to_string(),
                    description: Some(
                        "JSON schema for the /resend_device_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_device"),
                    name: "get_device".to_string(),
                    description: Some(
                        "JSON schema for the /get_device endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_device"),
                    name: "delete_device".to_string(),
                    description: Some(
                        "JSON schema for the /delete_device endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_device_posture_attributes"),
                    name: "get_device_posture_attributes".to_string(),
                    description: Some(
                        "JSON schema for the /get_device_posture_attributes endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_custom_device_posture_attributes"),
                    name: "set_custom_device_posture_attributes".to_string(),
                    description: Some(
                        "JSON schema for the /set_custom_device_posture_attributes endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_custom_device_posture_attributes"),
                    name: "delete_custom_device_posture_attributes".to_string(),
                    description: Some(
                        "JSON schema for the /delete_custom_device_posture_attributes endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "authorize_device"),
                    name: "authorize_device".to_string(),
                    description: Some(
                        "JSON schema for the /authorize_device endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_device_invites"),
                    name: "list_device_invites".to_string(),
                    description: Some(
                        "JSON schema for the /list_device_invites endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_device_invites"),
                    name: "create_device_invites".to_string(),
                    description: Some(
                        "JSON schema for the /create_device_invites endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "expire_device_key"),
                    name: "expire_device_key".to_string(),
                    description: Some(
                        "JSON schema for the /expire_device_key endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_device_ip"),
                    name: "set_device_ip".to_string(),
                    description: Some(
                        "JSON schema for the /set_device_ip endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_device_key"),
                    name: "update_device_key".to_string(),
                    description: Some(
                        "JSON schema for the /update_device_key endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_device_name"),
                    name: "set_device_name".to_string(),
                    description: Some(
                        "JSON schema for the /set_device_name endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_device_routes"),
                    name: "list_device_routes".to_string(),
                    description: Some(
                        "JSON schema for the /list_device_routes endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_device_routes"),
                    name: "set_device_routes".to_string(),
                    description: Some(
                        "JSON schema for the /set_device_routes endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_device_tags"),
                    name: "set_device_tags".to_string(),
                    description: Some(
                        "JSON schema for the /set_device_tags endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_posture_integration"),
                    name: "get_posture_integration".to_string(),
                    description: Some(
                        "JSON schema for the /get_posture_integration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_posture_integration"),
                    name: "delete_posture_integration".to_string(),
                    description: Some(
                        "JSON schema for the /delete_posture_integration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_posture_integration"),
                    name: "update_posture_integration".to_string(),
                    description: Some(
                        "JSON schema for the /update_posture_integration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_policy_file"),
                    name: "get_policy_file".to_string(),
                    description: Some(
                        "JSON schema for the /get_policy_file endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_policy_file"),
                    name: "set_policy_file".to_string(),
                    description: Some(
                        "JSON schema for the /set_policy_file endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "preview_rule_matches"),
                    name: "preview_rule_matches".to_string(),
                    description: Some(
                        "JSON schema for the /preview_rule_matches endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "validate_and_test_policy_file"),
                    name: "validate_and_test_policy_file".to_string(),
                    description: Some(
                        "JSON schema for the /validate_and_test_policy_file endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_aws_external_id"),
                    name: "get_aws_external_id".to_string(),
                    description: Some(
                        "JSON schema for the /get_aws_external_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "validate_aws_external_id"),
                    name: "validate_aws_external_id".to_string(),
                    description: Some(
                        "JSON schema for the /validate_aws_external_id endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_contacts"),
                    name: "get_contacts".to_string(),
                    description: Some(
                        "JSON schema for the /get_contacts endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_contact"),
                    name: "update_contact".to_string(),
                    description: Some(
                        "JSON schema for the /update_contact endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "resend_contact_verification_email"),
                    name: "resend_contact_verification_email".to_string(),
                    description: Some(
                        "JSON schema for the /resend_contact_verification_email endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_tailnet_devices"),
                    name: "list_tailnet_devices".to_string(),
                    description: Some(
                        "JSON schema for the /list_tailnet_devices endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_dns_nameservers"),
                    name: "list_dns_nameservers".to_string(),
                    description: Some(
                        "JSON schema for the /list_dns_nameservers endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_dns_nameservers"),
                    name: "set_dns_nameservers".to_string(),
                    description: Some(
                        "JSON schema for the /set_dns_nameservers endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_dns_preferences"),
                    name: "get_dns_preferences".to_string(),
                    description: Some(
                        "JSON schema for the /get_dns_preferences endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_dns_preferences"),
                    name: "set_dns_preferences".to_string(),
                    description: Some(
                        "JSON schema for the /set_dns_preferences endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_dns_search_paths"),
                    name: "list_dns_search_paths".to_string(),
                    description: Some(
                        "JSON schema for the /list_dns_search_paths endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_dns_search_paths"),
                    name: "set_dns_search_paths".to_string(),
                    description: Some(
                        "JSON schema for the /set_dns_search_paths endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_split_dns"),
                    name: "get_split_dns".to_string(),
                    description: Some(
                        "JSON schema for the /get_split_dns endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_split_dns"),
                    name: "set_split_dns".to_string(),
                    description: Some(
                        "JSON schema for the /set_split_dns endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_split_dns"),
                    name: "update_split_dns".to_string(),
                    description: Some(
                        "JSON schema for the /update_split_dns endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_tailnet_keys"),
                    name: "list_tailnet_keys".to_string(),
                    description: Some(
                        "JSON schema for the /list_tailnet_keys endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_auth_key"),
                    name: "create_auth_key".to_string(),
                    description: Some(
                        "JSON schema for the /create_auth_key endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_key"),
                    name: "get_key".to_string(),
                    description: Some(
                        "JSON schema for the /get_key endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_key"),
                    name: "delete_key".to_string(),
                    description: Some(
                        "JSON schema for the /delete_key endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_configuration_audit_logs"),
                    name: "list_configuration_audit_logs".to_string(),
                    description: Some(
                        "JSON schema for the /list_configuration_audit_logs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_network_flow_logs"),
                    name: "list_network_flow_logs".to_string(),
                    description: Some(
                        "JSON schema for the /list_network_flow_logs endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_log_streaming_configuration"),
                    name: "get_log_streaming_configuration".to_string(),
                    description: Some(
                        "JSON schema for the /get_log_streaming_configuration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "set_log_streaming_configuration"),
                    name: "set_log_streaming_configuration".to_string(),
                    description: Some(
                        "JSON schema for the /set_log_streaming_configuration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "disable_log_streaming"),
                    name: "disable_log_streaming".to_string(),
                    description: Some(
                        "JSON schema for the /disable_log_streaming endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_log_streaming_status"),
                    name: "get_log_streaming_status".to_string(),
                    description: Some(
                        "JSON schema for the /get_log_streaming_status endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_posture_integrations"),
                    name: "get_posture_integrations".to_string(),
                    description: Some(
                        "JSON schema for the /get_posture_integrations endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_posture_integration"),
                    name: "create_posture_integration".to_string(),
                    description: Some(
                        "JSON schema for the /create_posture_integration endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_tailnet_settings"),
                    name: "get_tailnet_settings".to_string(),
                    description: Some(
                        "JSON schema for the /get_tailnet_settings endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_tailnet_settings"),
                    name: "update_tailnet_settings".to_string(),
                    description: Some(
                        "JSON schema for the /update_tailnet_settings endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_user_invites"),
                    name: "list_user_invites".to_string(),
                    description: Some(
                        "JSON schema for the /list_user_invites endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_user_invites"),
                    name: "create_user_invites".to_string(),
                    description: Some(
                        "JSON schema for the /create_user_invites endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_users"),
                    name: "list_users".to_string(),
                    description: Some(
                        "JSON schema for the /list_users endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "list_webhooks"),
                    name: "list_webhooks".to_string(),
                    description: Some(
                        "JSON schema for the /list_webhooks endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "create_webhook"),
                    name: "create_webhook".to_string(),
                    description: Some(
                        "JSON schema for the /create_webhook endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_user_invite"),
                    name: "get_user_invite".to_string(),
                    description: Some(
                        "JSON schema for the /get_user_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_user_invite"),
                    name: "delete_user_invite".to_string(),
                    description: Some(
                        "JSON schema for the /delete_user_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "resend_user_invite"),
                    name: "resend_user_invite".to_string(),
                    description: Some(
                        "JSON schema for the /resend_user_invite endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_user"),
                    name: "get_user".to_string(),
                    description: Some(
                        "JSON schema for the /get_user endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "approve_user"),
                    name: "approve_user".to_string(),
                    description: Some(
                        "JSON schema for the /approve_user endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_user"),
                    name: "delete_user".to_string(),
                    description: Some(
                        "JSON schema for the /delete_user endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "restore_user"),
                    name: "restore_user".to_string(),
                    description: Some(
                        "JSON schema for the /restore_user endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_user_role"),
                    name: "update_user_role".to_string(),
                    description: Some(
                        "JSON schema for the /update_user_role endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "suspend_user"),
                    name: "suspend_user".to_string(),
                    description: Some(
                        "JSON schema for the /suspend_user endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "get_webhook"),
                    name: "get_webhook".to_string(),
                    description: Some(
                        "JSON schema for the /get_webhook endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "delete_webhook"),
                    name: "delete_webhook".to_string(),
                    description: Some(
                        "JSON schema for the /delete_webhook endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "update_webhook"),
                    name: "update_webhook".to_string(),
                    description: Some(
                        "JSON schema for the /update_webhook endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "rotate_webhook_secret"),
                    name: "rotate_webhook_secret".to_string(),
                    description: Some(
                        "JSON schema for the /rotate_webhook_secret endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
            Annotated {
                raw: RawResource {
                    uri: format!("/schema/{}", "test_webhook"),
                    name: "test_webhook".to_string(),
                    description: Some(
                        "JSON schema for the /test_webhook endpoint (fields, types, docs, envelope)"
                            .to_string(),
                    ),
                    mime_type: Some("application/json".to_string()),
                    size: None,
                },
                annotations: Default::default(),
            },
        ];
        std::future::ready(Ok(ListResourcesResult { resources, next_cursor: None }))
    }

    /// Implements MCP resource fetching for schema resources by URI
    fn read_resource(
        &self,
        request: ReadResourceRequestParam,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResult, McpError>> + Send + '_ {
        use agenterra_rmcp::model::{ResourceContents, ReadResourceResult};
        let uri = request.uri;
        let prefix = "/schema/";
        let result = if let Some(endpoint) = uri.strip_prefix(prefix) {
            let ep_lower = endpoint.to_lowercase();
            let schema_json = match ep_lower.as_str() {
                "accept_device_invite" => include_str!("../../schemas/accept_device_invite.json"),
                "get_device_invite" => include_str!("../../schemas/get_device_invite.json"),
                "delete_device_invite" => include_str!("../../schemas/delete_device_invite.json"),
                "resend_device_invite" => include_str!("../../schemas/resend_device_invite.json"),
                "get_device" => include_str!("../../schemas/get_device.json"),
                "delete_device" => include_str!("../../schemas/delete_device.json"),
                "get_device_posture_attributes" => include_str!("../../schemas/get_device_posture_attributes.json"),
                "set_custom_device_posture_attributes" => include_str!("../../schemas/set_custom_device_posture_attributes.json"),
                "delete_custom_device_posture_attributes" => include_str!("../../schemas/delete_custom_device_posture_attributes.json"),
                "authorize_device" => include_str!("../../schemas/authorize_device.json"),
                "list_device_invites" => include_str!("../../schemas/list_device_invites.json"),
                "create_device_invites" => include_str!("../../schemas/create_device_invites.json"),
                "expire_device_key" => include_str!("../../schemas/expire_device_key.json"),
                "set_device_ip" => include_str!("../../schemas/set_device_ip.json"),
                "update_device_key" => include_str!("../../schemas/update_device_key.json"),
                "set_device_name" => include_str!("../../schemas/set_device_name.json"),
                "list_device_routes" => include_str!("../../schemas/list_device_routes.json"),
                "set_device_routes" => include_str!("../../schemas/set_device_routes.json"),
                "set_device_tags" => include_str!("../../schemas/set_device_tags.json"),
                "get_posture_integration" => include_str!("../../schemas/get_posture_integration.json"),
                "delete_posture_integration" => include_str!("../../schemas/delete_posture_integration.json"),
                "update_posture_integration" => include_str!("../../schemas/update_posture_integration.json"),
                "get_policy_file" => include_str!("../../schemas/get_policy_file.json"),
                "set_policy_file" => include_str!("../../schemas/set_policy_file.json"),
                "preview_rule_matches" => include_str!("../../schemas/preview_rule_matches.json"),
                "validate_and_test_policy_file" => include_str!("../../schemas/validate_and_test_policy_file.json"),
                "get_aws_external_id" => include_str!("../../schemas/get_aws_external_id.json"),
                "validate_aws_external_id" => include_str!("../../schemas/validate_aws_external_id.json"),
                "get_contacts" => include_str!("../../schemas/get_contacts.json"),
                "update_contact" => include_str!("../../schemas/update_contact.json"),
                "resend_contact_verification_email" => include_str!("../../schemas/resend_contact_verification_email.json"),
                "list_tailnet_devices" => include_str!("../../schemas/list_tailnet_devices.json"),
                "list_dns_nameservers" => include_str!("../../schemas/list_dns_nameservers.json"),
                "set_dns_nameservers" => include_str!("../../schemas/set_dns_nameservers.json"),
                "get_dns_preferences" => include_str!("../../schemas/get_dns_preferences.json"),
                "set_dns_preferences" => include_str!("../../schemas/set_dns_preferences.json"),
                "list_dns_search_paths" => include_str!("../../schemas/list_dns_search_paths.json"),
                "set_dns_search_paths" => include_str!("../../schemas/set_dns_search_paths.json"),
                "get_split_dns" => include_str!("../../schemas/get_split_dns.json"),
                "set_split_dns" => include_str!("../../schemas/set_split_dns.json"),
                "update_split_dns" => include_str!("../../schemas/update_split_dns.json"),
                "list_tailnet_keys" => include_str!("../../schemas/list_tailnet_keys.json"),
                "create_auth_key" => include_str!("../../schemas/create_auth_key.json"),
                "get_key" => include_str!("../../schemas/get_key.json"),
                "delete_key" => include_str!("../../schemas/delete_key.json"),
                "list_configuration_audit_logs" => include_str!("../../schemas/list_configuration_audit_logs.json"),
                "list_network_flow_logs" => include_str!("../../schemas/list_network_flow_logs.json"),
                "get_log_streaming_configuration" => include_str!("../../schemas/get_log_streaming_configuration.json"),
                "set_log_streaming_configuration" => include_str!("../../schemas/set_log_streaming_configuration.json"),
                "disable_log_streaming" => include_str!("../../schemas/disable_log_streaming.json"),
                "get_log_streaming_status" => include_str!("../../schemas/get_log_streaming_status.json"),
                "get_posture_integrations" => include_str!("../../schemas/get_posture_integrations.json"),
                "create_posture_integration" => include_str!("../../schemas/create_posture_integration.json"),
                "get_tailnet_settings" => include_str!("../../schemas/get_tailnet_settings.json"),
                "update_tailnet_settings" => include_str!("../../schemas/update_tailnet_settings.json"),
                "list_user_invites" => include_str!("../../schemas/list_user_invites.json"),
                "create_user_invites" => include_str!("../../schemas/create_user_invites.json"),
                "list_users" => include_str!("../../schemas/list_users.json"),
                "list_webhooks" => include_str!("../../schemas/list_webhooks.json"),
                "create_webhook" => include_str!("../../schemas/create_webhook.json"),
                "get_user_invite" => include_str!("../../schemas/get_user_invite.json"),
                "delete_user_invite" => include_str!("../../schemas/delete_user_invite.json"),
                "resend_user_invite" => include_str!("../../schemas/resend_user_invite.json"),
                "get_user" => include_str!("../../schemas/get_user.json"),
                "approve_user" => include_str!("../../schemas/approve_user.json"),
                "delete_user" => include_str!("../../schemas/delete_user.json"),
                "restore_user" => include_str!("../../schemas/restore_user.json"),
                "update_user_role" => include_str!("../../schemas/update_user_role.json"),
                "suspend_user" => include_str!("../../schemas/suspend_user.json"),
                "get_webhook" => include_str!("../../schemas/get_webhook.json"),
                "delete_webhook" => include_str!("../../schemas/delete_webhook.json"),
                "update_webhook" => include_str!("../../schemas/update_webhook.json"),
                "rotate_webhook_secret" => include_str!("../../schemas/rotate_webhook_secret.json"),
                "test_webhook" => include_str!("../../schemas/test_webhook.json"),
                _ => return std::future::ready(Err(McpError::resource_not_found(
                    format!("Schema not found for endpoint '{}': unknown endpoint", endpoint),
                    None,
                ))),
            };
            let resource =
                ResourceContents::text(schema_json, format!("/schema/{ep_lower}"));
            Ok(ReadResourceResult {
                contents: vec![resource],
            })
        } else {
            Err(McpError::resource_not_found(
                format!("Unknown resource URI: {uri}"),
                None,
            ))
        };
        std::future::ready(result)
    }
}
