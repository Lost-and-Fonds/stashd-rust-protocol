//! Native RPC v1 envelope, frame length and WIT value codecs.

mod frame;
mod strict;
mod value;

pub use frame::{Frame, FrameSizeError, Payload, decode_frame, encode_frame, frame_length};
pub use value::{Borrowed, DecimalI64, DecimalU64, FiniteF64, Handle, Outcome, Resource};

pub(crate) mod codegen {
    pub use super::DecodeError;
    pub use super::value::*;
    pub use serde_json::value::RawValue;
}

use serde::Serialize;
use serde_json::value::RawValue;
use std::{error::Error, fmt};

use crate::Method;

/// A method's canonical native RPC argument record and corresponding result.
pub trait Call: WireValue {
    const METHOD: Method;
    type Reply: WireValue;
}

/// A value with a canonical native RPC v1 representation.
pub trait WireValue: value::Decode + Serialize {}

impl<T: value::Decode + Serialize> WireValue for T {}

/// A malformed JSON document or a value that does not match its WIT signature.
#[derive(Debug)]
pub enum DecodeError {
    Json(serde_json::Error),
    Invalid(String),
}

impl DecodeError {
    pub(crate) fn invalid(reason: impl Into<String>) -> Self {
        Self::Invalid(reason.into())
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => error.fmt(out),
            Self::Invalid(reason) => out.write_str(reason),
        }
    }
}

impl Error for DecodeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<serde_json::Error> for DecodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Decode a native RPC value, checking the entire JSON tree for duplicate
/// members before interpreting its WIT type. JSON documents stored in opaque
/// WIT strings are not parsed by this codec.
pub fn decode<T: WireValue>(bytes: &[u8]) -> Result<T, DecodeError> {
    validate_json(bytes)?;
    let raw: &RawValue = serde_json::from_slice(bytes)?;
    T::read(raw)
}

/// Check JSON syntax, including Unicode strings and recursive member uniqueness.
pub fn validate_json(bytes: &[u8]) -> Result<(), DecodeError> {
    strict::validate(bytes)?;
    Ok(())
}

/// Encode a native RPC value. Callers check their peer's frame budget on the
/// returned UTF-8 bytes before transmission.
pub fn encode<T: WireValue>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(value)
}
