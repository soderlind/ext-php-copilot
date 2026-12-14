//! Conversion seam between PHP values and `serde_json::Value`.
//!
//! Same mapping as `json_encode`: lists (sequential integer keys from 0,
//! including `[]`) become JSON arrays, every other PHP array a JSON object. Objects, resources and
//! non-finite floats are rejected with the path of the offending value.

use copilot_config::Input;
use ext_php_rs::exception::PhpResult;
use ext_php_rs::types::{ArrayKey, ZendHashTable, Zval};
use serde_json::{Map, Number, Value};

use crate::options::to_php_error;

/// Reads an `array|string|null` options argument. Strings are JSON (deprecated).
pub fn input<'a>(arg: Option<&'a Zval>, name: &str) -> PhpResult<Input<'a>> {
    let Some(zval) = arg.map(Zval::dereference) else {
        return Ok(Input::None);
    };

    if zval.is_null() {
        Ok(Input::None)
    } else if zval.is_string() {
        zval.str()
            .map(Input::Json)
            .ok_or_else(|| to_php_error(format!("{name} must be valid UTF-8")))
    } else if zval.is_array() {
        to_value(zval, name).map(Input::Value)
    } else {
        Err(to_php_error(format!(
            "{name} must be an array or JSON string"
        )))
    }
}

pub fn to_value(zval: &Zval, path: &str) -> PhpResult<Value> {
    let zval = zval.dereference();

    if zval.is_null() {
        return Ok(Value::Null);
    }
    if let Some(value) = zval.bool() {
        return Ok(Value::Bool(value));
    }
    if let Some(value) = zval.long() {
        return Ok(Value::from(value));
    }
    if let Some(value) = zval.double() {
        return Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| unsupported(path));
    }
    if zval.is_string() {
        return zval
            .str()
            .map(|value| Value::String(value.to_string()))
            .ok_or_else(|| to_php_error(format!("{path} must be valid UTF-8")));
    }
    if let Some(array) = zval.array() {
        return array_to_value(array, path);
    }

    Err(unsupported(path))
}

fn array_to_value(array: &ZendHashTable, path: &str) -> PhpResult<Value> {
    if array.has_sequential_keys() {
        return array
            .values()
            .enumerate()
            .map(|(index, item)| to_value(item, &format!("{path}[{index}]")))
            .collect::<PhpResult<Vec<_>>>()
            .map(Value::Array);
    }

    let mut map = Map::with_capacity(array.len());
    for (key, item) in array.iter() {
        let key = match key {
            ArrayKey::Long(index) => index.to_string(),
            other => String::try_from(other).map_err(|_| unsupported(path))?,
        };
        let value = to_value(item, &format!("{path}.{key}"))?;
        map.insert(key, value);
    }

    Ok(Value::Object(map))
}

pub fn from_value(value: Value) -> PhpResult<Zval> {
    let mut zval = Zval::new();

    match value {
        Value::Null => zval.set_null(),
        Value::Bool(value) => zval.set_bool(value),
        Value::Number(number) => match number.as_i64() {
            Some(value) => zval.set_long(value),
            None => zval.set_double(number.as_f64().unwrap_or(f64::NAN)),
        },
        Value::String(value) => zval.set_string(&value, false).map_err(to_php_error)?,
        Value::Array(items) => {
            let mut array = ZendHashTable::with_capacity(len_u32(items.len()));
            for item in items {
                array.push(from_value(item)?).map_err(to_php_error)?;
            }
            zval.set_hashtable(array);
        }
        Value::Object(map) => {
            let mut array = ZendHashTable::with_capacity(len_u32(map.len()));
            for (key, item) in map {
                array
                    .insert(key.as_str(), from_value(item)?)
                    .map_err(to_php_error)?;
            }
            zval.set_hashtable(array);
        }
    }

    Ok(zval)
}

/// Serializes an SDK result into a native PHP value.
pub fn to_php<T: serde::Serialize>(value: &T) -> PhpResult<Zval> {
    from_value(serde_json::to_value(value).map_err(to_php_error)?)
}

fn len_u32(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

fn unsupported(path: &str) -> ext_php_rs::exception::PhpException {
    to_php_error(format!("unsupported value at {path}"))
}
