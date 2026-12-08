use std::{error::Error, fmt};

use serde_json::value::RawValue;

use super::{DecodeError, WireValue, validate_json, value::Object};

/// A lifecycle envelope after duplicate-member and envelope validation.
///
/// Method support, invocation matching and request correlation are endpoint
/// responsibilities; a decoded frame alone does not establish them.
pub enum Frame<'a> {
    Request {
        id: String,
        invocation: String,
        method: String,
        params: Payload<'a>,
    },
    Response {
        id: String,
        invocation: String,
        result: Payload<'a>,
    },
}

/// An untouched JSON fragment from a validated RPC frame.
#[derive(Clone, Copy)]
pub struct Payload<'a>(&'a RawValue);

impl<'a> Payload<'a> {
    pub fn as_bytes(self) -> &'a [u8] {
        self.0.get().as_bytes()
    }

    pub fn decode<T: WireValue>(self) -> Result<T, DecodeError> {
        T::read(self.0)
    }
}

/// Validate and decode the JSON bytes of a post-hello frame.
pub fn decode_frame(bytes: &[u8]) -> Result<Frame<'_>, DecodeError> {
    validate_json(bytes)?;
    let mut fields = Object::read(serde_json::from_slice(bytes)?)?;
    let kind: String = fields.take("kind")?;
    let version: u32 = fields.take("protocol")?;
    let id: String = fields.take("id")?;
    let invocation: String = fields.take("invocation")?;
    if version != 1 || id.is_empty() || invocation.is_empty() {
        return Err(DecodeError::invalid("Invalid RPC v1 lifecycle envelope"));
    }
    let frame = match kind.as_str() {
        "request" => {
            let method: String = fields.take("method")?;
            let params = fields.raw("params")?;
            if !params.get().starts_with('{') || method.is_empty() {
                return Err(DecodeError::invalid("Invalid RPC v1 request"));
            }
            Frame::Request {
                id,
                invocation,
                method,
                params: Payload(params),
            }
        }
        "response" => Frame::Response {
            id,
            invocation,
            result: Payload(fields.raw("result")?),
        },
        _ => return Err(DecodeError::invalid("Unknown RPC v1 frame kind")),
    };
    fields.finish()?;
    Ok(frame)
}

/// The encoded payload is empty or exceeds the selected directional limit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameSizeError;

impl fmt::Display for FrameSizeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Invalid RPC v1 frame size")
    }
}

impl Error for FrameSizeError {}

/// Check an incoming header before allocating the payload buffer.
pub fn frame_length(header: [u8; 4], maximum: u32) -> Result<usize, FrameSizeError> {
    let bytes = u32::from_be_bytes(header);
    if bytes == 0 || bytes > maximum {
        return Err(FrameSizeError);
    }
    usize::try_from(bytes).map_err(|_| FrameSizeError)
}

/// Prefix encoded JSON bytes with their length after checking the peer's limit.
pub fn encode_frame(payload: &[u8], maximum: u32) -> Result<Vec<u8>, FrameSizeError> {
    let length = u32::try_from(payload.len()).map_err(|_| FrameSizeError)?;
    let header = length.to_be_bytes();
    frame_length(header, maximum)?;
    let mut frame = header.to_vec();
    frame.extend_from_slice(payload);
    Ok(frame)
}
