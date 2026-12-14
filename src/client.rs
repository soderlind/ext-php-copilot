use ext_php_rs::exception::PhpResult;
use ext_php_rs::prelude::*;
use github_copilot_sdk::Client;

use crate::handle::LiveHandle;
use crate::options::{to_json, to_php_error};
use crate::runtime::runtime;
use crate::session::CopilotSession;

#[php_class]
#[php(name = "Copilot\\Client")]
pub struct CopilotClient {
    client: LiveHandle<Client>,
}

#[php_impl]
impl CopilotClient {
    pub fn __construct(options_json: Option<String>) -> PhpResult<Self> {
        let options =
            copilot_config::client_options(options_json.as_deref()).map_err(to_php_error)?;
        let client = runtime()
            .block_on(Client::start(options))
            .map_err(to_php_error)?;

        Ok(Self {
            client: LiveHandle::new(client, "client mutex poisoned", "Copilot client is stopped"),
        })
    }

    pub fn ping(&self, message: Option<String>) -> PhpResult<String> {
        let response = self
            .client
            .run(|c| async move { c.ping(message.as_deref()).await })?;
        to_json(&response)
    }

    pub fn models_json(&self) -> PhpResult<String> {
        to_json(&self.client.run(|c| async move { c.list_models().await })?)
    }

    pub fn status_json(&self) -> PhpResult<String> {
        to_json(&self.client.run(|c| async move { c.get_status().await })?)
    }

    pub fn auth_status_json(&self) -> PhpResult<String> {
        to_json(
            &self
                .client
                .run(|c| async move { c.get_auth_status().await })?,
        )
    }

    pub fn call_json(&self, method: String, params_json: Option<String>) -> PhpResult<String> {
        let params = match params_json {
            Some(raw) if !raw.trim().is_empty() => {
                Some(serde_json::from_str(&raw).map_err(to_php_error)?)
            }
            _ => None,
        };
        let response = self
            .client
            .run(|c| async move { c.call(&method, params).await })?;
        to_json(&response)
    }

    pub fn create_session(&self, config_json: Option<String>) -> PhpResult<CopilotSession> {
        let config =
            copilot_config::session_config(config_json.as_deref()).map_err(to_php_error)?;
        let session = self
            .client
            .run(|c| async move { c.create_session(config).await })?;
        Ok(CopilotSession::new(session))
    }

    pub fn resume_session(
        &self,
        session_id: String,
        config_json: Option<String>,
    ) -> PhpResult<CopilotSession> {
        let config = copilot_config::resume_config(session_id, config_json.as_deref())
            .map_err(to_php_error)?;
        let session = self
            .client
            .run(|c| async move { c.resume_session(config).await })?;
        Ok(CopilotSession::new(session))
    }

    pub fn stop(&self) -> PhpResult<()> {
        let Some(client) = self.client.take()? else {
            return Ok(());
        };
        runtime().block_on(client.stop()).map_err(to_php_error)
    }
}
