#![cfg_attr(windows, feature(abi_vectorcall))]

mod client;
mod handle;
mod options;
mod runtime;
mod session;
mod zval;

use ext_php_rs::prelude::*;

pub use client::CopilotClient;
pub use session::CopilotSession;

#[php_function]
pub fn copilot_sdk_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[php_module]
pub fn get_module(module: ModuleBuilder) -> ModuleBuilder {
    module
        .class::<CopilotClient>()
        .class::<CopilotSession>()
        .function(wrap_function!(copilot_sdk_version))
}
