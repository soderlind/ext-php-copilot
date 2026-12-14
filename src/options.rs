use ext_php_rs::exception::{PhpException, PhpResult};

pub fn to_json<T: serde::Serialize>(value: &T) -> PhpResult<String> {
    serde_json::to_string(value).map_err(to_php_error)
}

pub fn to_php_error(error: impl std::fmt::Display) -> PhpException {
    PhpException::from_message(error.to_string())
}
