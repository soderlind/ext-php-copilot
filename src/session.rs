use std::sync::Mutex;
use std::time::Duration;

use ext_php_rs::exception::PhpResult;
use ext_php_rs::prelude::*;
use ext_php_rs::types::Zval;
use github_copilot_sdk::session::Session;
use github_copilot_sdk::subscription::RecvErrorKind;
use github_copilot_sdk::{EventSubscription, SessionEvent};
use tokio::time::{Instant, timeout_at};

use crate::handle::LiveHandle;
use crate::options::{to_json, to_php_error};
use crate::runtime::runtime;
use crate::zval::{input, to_php};

const DISCONNECTED: &str = "Copilot session is disconnected";

#[php_class]
#[php(name = "Copilot\\Session")]
pub struct CopilotSession {
    session: LiveHandle<Session>,
    events: Mutex<Option<EventSubscription>>,
}

#[php_impl]
impl CopilotSession {
    pub fn id(&self) -> PhpResult<String> {
        Ok(self.session.get()?.id().to_string())
    }

    pub fn workspace_path(&self) -> PhpResult<Option<String>> {
        Ok(self
            .session
            .get()?
            .workspace_path()
            .map(|path| path.to_string_lossy().into_owned()))
    }

    pub fn remote_url(&self) -> PhpResult<Option<String>> {
        Ok(self.session.get()?.remote_url().map(ToString::to_string))
    }

    pub fn capabilities(&self) -> PhpResult<Zval> {
        to_php(&self.session.get()?.capabilities())
    }

    pub fn capabilities_json(&self) -> PhpResult<String> {
        to_json(&self.session.get()?.capabilities())
    }

    pub fn send(&self, prompt: String, options: Option<&Zval>) -> PhpResult<String> {
        let options = copilot_config::message_options(prompt, input(options, "options")?)
            .map_err(to_php_error)?;
        self.session.run(|s| async move { s.send(options).await })
    }

    pub fn send_and_wait(&self, prompt: String, options: Option<&Zval>) -> PhpResult<Zval> {
        let options = copilot_config::message_options(prompt, input(options, "options")?)
            .map_err(to_php_error)?;
        let event = self
            .session
            .run(|s| async move { s.send_and_wait(options).await })?;
        to_php(&event)
    }

    pub fn send_and_wait_json(&self, prompt: String, options: Option<&Zval>) -> PhpResult<String> {
        let options = copilot_config::message_options(prompt, input(options, "options")?)
            .map_err(to_php_error)?;
        let event = self
            .session
            .run(|s| async move { s.send_and_wait(options).await })?;
        to_json(&event)
    }

    pub fn messages(&self) -> PhpResult<Zval> {
        to_php(&self.session.run(|s| async move { s.get_events().await })?)
    }

    pub fn messages_json(&self) -> PhpResult<String> {
        to_json(&self.session.run(|s| async move { s.get_events().await })?)
    }

    /// Returns the next event, or null when none arrives within the timeout.
    /// Events dropped because the reader fell behind are skipped; a closed
    /// stream throws, since no further events can ever arrive.
    pub fn next_event(&self, timeout_ms: Option<u64>) -> PhpResult<Option<Zval>> {
        self.receive(timeout_ms)?
            .map(|event| to_php(&event))
            .transpose()
    }

    pub fn next_event_json(&self, timeout_ms: Option<u64>) -> PhpResult<Option<String>> {
        self.receive(timeout_ms)?
            .map(|event| to_json(&event))
            .transpose()
    }

    pub fn abort(&self) -> PhpResult<()> {
        self.session.run(|s| async move { s.abort().await })
    }

    pub fn set_model(&self, model: String, options: Option<&Zval>) -> PhpResult<()> {
        let options =
            copilot_config::set_model_options(input(options, "options")?).map_err(to_php_error)?;
        self.session
            .run(|s| async move { s.set_model(&model, options).await })
    }

    pub fn disconnect(&self) -> PhpResult<()> {
        let Some(session) = self.session.take()? else {
            return Ok(());
        };
        if let Ok(mut events) = self.events.lock() {
            events.take();
        }
        runtime()
            .block_on(session.disconnect())
            .map_err(to_php_error)
    }
}

impl CopilotSession {
    fn receive(&self, timeout_ms: Option<u64>) -> PhpResult<Option<SessionEvent>> {
        let mut guard = self
            .events
            .lock()
            .map_err(|_| to_php_error("event subscription mutex poisoned"))?;
        let events = guard.as_mut().ok_or_else(|| to_php_error(DISCONNECTED))?;
        let deadline = Instant::now() + Duration::from_millis(timeout_ms.unwrap_or(0));

        runtime().block_on(next_event(events, deadline))
    }

    pub fn new(session: Session) -> Self {
        let events = session.subscribe();

        Self {
            session: LiveHandle::new(session, "session mutex poisoned", DISCONNECTED),
            events: Mutex::new(Some(events)),
        }
    }
}

async fn next_event(
    events: &mut EventSubscription,
    deadline: Instant,
) -> PhpResult<Option<SessionEvent>> {
    loop {
        match timeout_at(deadline, events.recv()).await {
            Err(_elapsed) => return Ok(None),
            Ok(Ok(event)) => return Ok(Some(event)),
            Ok(Err(error)) => match error.kind() {
                RecvErrorKind::Lagged(_) => continue,
                _ => return Err(to_php_error("Copilot session event stream is closed")),
            },
        }
    }
}
