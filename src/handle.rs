use std::fmt::Display;
use std::future::Future;
use std::sync::{Arc, Mutex};

use ext_php_rs::exception::PhpResult;

use crate::options::to_php_error;
use crate::runtime::runtime;

/// A native SDK object owned by a PHP object until it is released.
///
/// Callers get a cloned `Arc` and the lock is released before any blocking
/// call, so a slow RPC never holds the handle's mutex. Once released, every
/// access fails with the handle's `released` message.
pub struct LiveHandle<T> {
    inner: Mutex<Option<Arc<T>>>,
    poisoned: &'static str,
    released: &'static str,
}

impl<T> LiveHandle<T> {
    pub fn new(value: T, poisoned: &'static str, released: &'static str) -> Self {
        Self {
            inner: Mutex::new(Some(Arc::new(value))),
            poisoned,
            released,
        }
    }

    pub fn get(&self) -> PhpResult<Arc<T>> {
        self.inner
            .lock()
            .map_err(|_| to_php_error(self.poisoned))?
            .clone()
            .ok_or_else(|| to_php_error(self.released))
    }

    /// Detaches the object; returns `None` if it was already released.
    pub fn take(&self) -> PhpResult<Option<Arc<T>>> {
        Ok(self
            .inner
            .lock()
            .map_err(|_| to_php_error(self.poisoned))?
            .take())
    }

    /// Runs an SDK call on the live object and maps its error to a PHP exception.
    pub fn run<R, E, Fut>(&self, call: impl FnOnce(Arc<T>) -> Fut) -> PhpResult<R>
    where
        Fut: Future<Output = Result<R, E>>,
        E: Display,
    {
        let value = self.get()?;
        runtime().block_on(call(value)).map_err(to_php_error)
    }
}
