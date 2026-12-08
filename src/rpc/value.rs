use std::{collections::HashMap, fmt, marker::PhantomData};

use serde::{
    Deserializer, Serialize, Serializer,
    de::{Error, SeqAccess, Visitor},
    ser::SerializeMap,
};
use serde_json::value::RawValue;

use super::DecodeError;
use crate::ResourceKind;

pub trait Decode: Sized {
    fn read(raw: &RawValue) -> Result<Self, DecodeError>;
}

macro_rules! scalar {
    ($($typ:ty),+ $(,)?) => {$(
        impl Decode for $typ {
            fn read(raw: &RawValue) -> Result<Self, DecodeError> {
                Ok(serde_json::from_str(raw.get())?)
            }
        }
    )+};
}

scalar!((), bool, String, u8, u16, u32, i8, i16, i32);

impl<T: Decode> Decode for Option<T> {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        if raw.get() == "null" {
            Ok(None)
        } else {
            Ok(Some(T::read(raw)?))
        }
    }
}

impl<T: Decode> Decode for Vec<T> {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        struct List<T>(PhantomData<T>);

        impl<'de, T: Decode> Visitor<'de> for List<T> {
            type Value = Vec<T>;

            fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str("a WIT list")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut input: A) -> Result<Vec<T>, A::Error> {
                let mut values = Vec::new();
                while let Some(raw) = input.next_element::<&RawValue>()? {
                    values.push(T::read(raw).map_err(A::Error::custom)?);
                }
                Ok(values)
            }
        }

        let mut parser = serde_json::Deserializer::from_str(raw.get());
        Ok(parser.deserialize_seq(List(PhantomData))?)
    }
}

pub struct Object<'a>(HashMap<String, &'a RawValue>);

impl<'a> Object<'a> {
    pub fn read(raw: &'a RawValue) -> Result<Self, DecodeError> {
        Ok(Self(serde_json::from_str(raw.get())?))
    }

    pub(super) fn raw(&mut self, key: &str) -> Result<&'a RawValue, DecodeError> {
        self.0
            .remove(key)
            .ok_or_else(|| DecodeError::invalid(format!("Missing WIT field {key:?}")))
    }

    pub fn take<T: Decode>(&mut self, key: &str) -> Result<T, DecodeError> {
        T::read(self.raw(key)?)
    }

    pub fn finish(self) -> Result<(), DecodeError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(DecodeError::invalid("Unknown WIT field"))
        }
    }
}

#[derive(Serialize)]
pub struct Tagged<T> {
    pub tag: &'static str,
    pub value: T,
}

pub struct Case<'a> {
    pub tag: String,
    pub value: Option<&'a RawValue>,
}

impl<'a> Case<'a> {
    pub fn read(raw: &'a RawValue) -> Result<Self, DecodeError> {
        if raw.get().starts_with('"') {
            return Ok(Self {
                tag: String::read(raw)?,
                value: None,
            });
        }
        let mut fields = Object::read(raw)?;
        let tag = fields.take("tag")?;
        let value = fields.raw("value")?;
        fields.finish()?;
        Ok(Self {
            tag,
            value: Some(value),
        })
    }
}

/// A WIT result, distinct from an RPC decoding failure.
#[derive(Debug, PartialEq)]
pub enum Outcome<T, E> {
    Ok(T),
    Error(E),
}

impl<T: Decode, E: Decode> Decode for Outcome<T, E> {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        let mut fields = Object::read(raw)?;
        let outcome = if fields.0.contains_key("ok") {
            Self::Ok(fields.take("ok")?)
        } else {
            Self::Error(fields.take("error")?)
        };
        fields.finish()?;
        Ok(outcome)
    }
}

impl<T: Serialize, E: Serialize> Serialize for Outcome<T, E> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::Ok(value) => map.serialize_entry("ok", value)?,
            Self::Error(error) => map.serialize_entry("error", error)?,
        }
        map.end()
    }
}

macro_rules! decimal {
    ($typ:ident, $number:ty, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $typ(pub $number);

        impl Decode for $typ {
            fn read(raw: &RawValue) -> Result<Self, DecodeError> {
                let text = String::read(raw)?;
                let number: $number = text
                    .parse()
                    .map_err(|_| DecodeError::invalid("WIT 64-bit integer is out of range"))?;
                if number.to_string() != text {
                    return Err(DecodeError::invalid("Non-canonical WIT 64-bit integer"));
                }
                Ok(Self(number))
            }
        }

        impl Serialize for $typ {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_str(&self.0)
            }
        }
    };
}

decimal!(
    DecimalU64,
    u64,
    "A WIT `u64`, encoded as a decimal JSON string."
);
decimal!(
    DecimalI64,
    i64,
    "A WIT `s64`, encoded as a decimal JSON string."
);

/// A WIT `f64` constrained to finite values, including on encode.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct FiniteF64(f64);

impl FiniteF64 {
    pub fn new(value: f64) -> Option<Self> {
        value.is_finite().then_some(Self(value))
    }

    pub fn get(self) -> f64 {
        self.0
    }
}

impl Decode for FiniteF64 {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        raw.get()
            .parse()
            .ok()
            .and_then(Self::new)
            .ok_or_else(|| DecodeError::invalid("Expected finite WIT f64"))
    }
}

/// A generated resource identity used in a WIT handle position.
pub trait Resource {
    const KIND: ResourceKind;
}

/// A typed wire handle. Its ID conveys no liveness or authority.
#[derive(Debug, PartialEq)]
pub struct Handle<R> {
    id: String,
    resource: PhantomData<R>,
}

impl<R: Resource> Handle<R> {
    pub fn new(id: String) -> Option<Self> {
        (!id.is_empty()).then_some(Self {
            id,
            resource: PhantomData,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

impl<R: Resource> Decode for Handle<R> {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        let mut outer = Object::read(raw)?;
        let mut parts = Object::read(outer.raw("$resource")?)?;
        outer.finish()?;
        let kind: String = parts.take("type")?;
        let id = parts.take("id")?;
        parts.finish()?;
        if kind != R::KIND.as_str() {
            return Err(DecodeError::invalid("Mismatched WIT resource type"));
        }
        Self::new(id).ok_or_else(|| DecodeError::invalid("Empty resource ID"))
    }
}

impl<R: Resource> Serialize for Handle<R> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Parts<'a> {
            #[serde(rename = "type")]
            kind: &'static str,
            id: &'a str,
        }
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(
            "$resource",
            &Parts {
                kind: R::KIND.as_str(),
                id: &self.id,
            },
        )?;
        map.end()
    }
}

/// The handle representation at a borrowed WIT position. The caller enforces
/// the borrow's runtime lifetime and cannot derive ownership from this value.
#[derive(Debug, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Borrowed<T>(pub T);

impl<T: Decode> Decode for Borrowed<T> {
    fn read(raw: &RawValue) -> Result<Self, DecodeError> {
        Ok(Self(T::read(raw)?))
    }
}
