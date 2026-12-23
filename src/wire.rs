//! Como cada valor viaja na API: decimal em texto, inteiro de 64 bits e parâmetros.

use std::collections::BTreeMap;
use std::fmt;

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use rust_decimal::Decimal;
use serde::de::{self, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::types::Nullable;

/// Valor que vai na rota ou na query.
pub trait ParamText {
    /// Texto do valor, ainda sem codificação de URL.
    fn param_text(&self) -> String;
}

impl<T: ParamText + ?Sized> ParamText for &T {
    fn param_text(&self) -> String {
        (**self).param_text()
    }
}

macro_rules! param_text_by_display {
    ($($ty:ty),*) => {$(
        impl ParamText for $ty {
            fn param_text(&self) -> String {
                self.to_string()
            }
        }
    )*};
}
param_text_by_display!(str, String, i32, i64, f64, bool, NaiveDate, Decimal);

impl ParamText for DateTime<Utc> {
    fn param_text(&self) -> String {
        self.to_rfc3339_opts(SecondsFormat::AutoSi, true)
    }
}

/// Junta o campo discriminador ao objeto de uma variante.
pub(crate) fn with_tag(
    name: &str,
    tag: &str,
    value: serde_json::Result<Value>,
) -> serde_json::Result<Value> {
    let mut value = value?;
    if let Value::Object(fields) = &mut value {
        fields.insert(name.to_owned(), Value::String(tag.to_owned()));
    }
    Ok(value)
}

/// Um valor único que viaja de forma própria.
trait Atom: Sized {
    fn put<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
    /// `None` quando o texto veio vazio.
    fn take<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Self>, D::Error>;
}

struct Raw<T>(Option<T>);
impl<'de, T: Atom> Deserialize<'de> for Raw<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::take(deserializer).map(Raw)
    }
}
struct Put<'a, T>(&'a T);
impl<T: Atom> Serialize for Put<'_, T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.put(serializer)
    }
}

impl Atom for Decimal {
    fn put<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }

    fn take<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Self>, D::Error> {
        struct Text;
        impl Visitor<'_> for Text {
            type Value = Option<Decimal>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("um decimal em texto")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
                if text.is_empty() {
                    return Ok(None);
                }
                Decimal::from_str_exact(text)
                    .or_else(|_| Decimal::from_scientific(text))
                    .map(Some)
                    .map_err(|_| E::custom("decimal inválido"))
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Some(value.into()))
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(Some(value.into()))
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                self.visit_str(&value.to_string())
            }
        }
        deserializer.deserialize_any(Text)
    }
}

impl Atom for i64 {
    fn put<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(*self)
    }

    fn take<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Self>, D::Error> {
        struct Digits;
        impl Visitor<'_> for Digits {
            type Value = Option<i64>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("um inteiro de 64 bits, em número ou texto")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
                if text.is_empty() {
                    return Ok(None);
                }
                text.parse()
                    .map(Some)
                    .map_err(|_| E::custom("inteiro inválido"))
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Some(value))
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                i64::try_from(value)
                    .map(Some)
                    .map_err(|_| E::custom("inteiro fora da faixa"))
            }
        }
        deserializer.deserialize_any(Digits)
    }
}

/// Onde o valor aparece: sozinho, opcional, anulável em lista ou em mapa.
pub trait Shape: Sized {
    fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>;
    fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>;
}

fn list<S: Serializer, T: Atom>(items: &[T], serializer: S) -> Result<S::Ok, S::Error> {
    let mut seq = serializer.serialize_seq(Some(items.len()))?;
    for item in items {
        seq.serialize_element(&Put(item))?;
    }
    seq.end()
}

macro_rules! shapes {
    ($($ty:ty),*) => {$(
        impl Shape for $ty {
            fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                self.put(serializer)
            }
            fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <$ty>::take(deserializer)?.ok_or_else(|| de::Error::custom("número vazio"))
            }
        }
        impl Shape for Option<$ty> {
            fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    Some(value) => value.put(serializer),
                    None => serializer.serialize_none(),
                }
            }
            fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(Option::<Raw<$ty>>::deserialize(deserializer)?.and_then(|raw| raw.0))
            }
        }
        impl Shape for Nullable<$ty> {
            fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                match self {
                    Nullable::Value(value) => value.put(serializer),
                    _ => serializer.serialize_none(),
                }
            }
            fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Option::<$ty>::decode(deserializer).map(Into::into)
            }
        }
        impl Shape for BTreeMap<String, $ty> {
            fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_map(self.iter().map(|(key, value)| (key, Put(value))))
            }
            fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(BTreeMap::<String, Raw<$ty>>::deserialize(deserializer)?.into_iter().filter_map(|(key, raw)| Some((key, raw.0?))).collect())
            }
        }
        impl Shape for Vec<$ty> {
            fn encode<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                list(self, serializer)
            }
            fn decode<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Ok(Vec::<Raw<$ty>>::deserialize(deserializer)?.into_iter().filter_map(|raw| raw.0).collect())
            }
        }
    )*};
}
shapes!(Decimal, i64);

/// `#[serde(with = "crate::wire::exact")]`: decimal em texto e inteiro de 64 bits.
pub mod exact {
    use super::{Deserializer, Serializer, Shape};

    pub fn serialize<T: Shape, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
        value.encode(serializer)
    }

    pub fn deserialize<'de, T: Shape, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<T, D::Error> {
        T::decode(deserializer)
    }
}

/// Decimal em que o texto vazio quer dizer "sem valor".
pub mod decimal_or_empty {
    use super::{Atom, Decimal, Deserializer, Serializer, Shape};

    pub fn serialize<S: Serializer>(
        value: &Option<Decimal>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => value.put(serializer),
            None => serializer.serialize_str(""),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Decimal>, D::Error> {
        Option::<Decimal>::decode(deserializer)
    }
}
