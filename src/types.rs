//! Tipos de apoio usados pelos modelos da API.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Texto secreto (senha, token, chave). Não aparece em `Debug`.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// Guarda um segredo.
    pub fn new(value: impl Into<String>) -> Self {
        Secret(value.into())
    }

    /// O valor em texto claro.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Consome o invólucro e devolve o texto claro.
    pub fn into_inner(self) -> String {
        self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

impl From<String> for Secret {
    fn from(value: String) -> Self {
        Secret(value)
    }
}

impl From<&str> for Secret {
    fn from(value: &str) -> Self {
        Secret(value.to_owned())
    }
}

/// Campo opcional que também aceita `null`.
///
/// Num `PATCH`, "não mexer" ([`Absent`](Self::Absent)) é diferente de "apagar o
/// valor" ([`Null`](Self::Null)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Nullable<T> {
    /// O campo não vai na requisição.
    #[default]
    Absent,
    /// O campo vai como `null`.
    Null,
    /// O campo vai com este valor.
    Value(T),
}

impl<T> Nullable<T> {
    /// O campo não vai na requisição.
    pub fn is_absent(&self) -> bool {
        matches!(self, Nullable::Absent)
    }

    /// Referência ao valor, se houver um.
    pub fn as_ref(&self) -> Option<&T> {
        match self {
            Nullable::Value(value) => Some(value),
            _ => None,
        }
    }

    /// O valor, se houver um. `Absent` e `Null` viram `None`.
    pub fn into_option(self) -> Option<T> {
        match self {
            Nullable::Value(value) => Some(value),
            _ => None,
        }
    }
}

impl<T> From<T> for Nullable<T> {
    fn from(value: T) -> Self {
        Nullable::Value(value)
    }
}

/// `None` vira [`Nullable::Null`]: quem passa um `Option` está dizendo o valor do campo.
impl<T> From<Option<T>> for Nullable<T> {
    fn from(value: Option<T>) -> Self {
        value.map_or(Nullable::Null, Nullable::Value)
    }
}

impl From<&str> for Nullable<String> {
    fn from(value: &str) -> Self {
        Nullable::Value(value.to_owned())
    }
}

impl From<&str> for Nullable<Secret> {
    fn from(value: &str) -> Self {
        Nullable::Value(value.into())
    }
}

impl From<String> for Nullable<Secret> {
    fn from(value: String) -> Self {
        Nullable::Value(value.into())
    }
}

impl From<i32> for Nullable<i64> {
    fn from(value: i32) -> Self {
        Nullable::Value(value.into())
    }
}

impl<T: Serialize> Serialize for Nullable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Nullable::Value(value) => serializer.serialize_some(value),
            _ => serializer.serialize_none(),
        }
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Nullable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::<T>::deserialize(deserializer).map(Into::into)
    }
}

/// Declara um enum de texto. Valor que esta versão do SDK não conhece cai em
/// `Unrecognized`, com o texto recebido.
macro_rules! string_enum {
    ($(#[$meta:meta])* pub enum $name:ident { $($variant:ident = $text:literal,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $(#[doc = concat!("`", $text, "`")] $variant,)*
            /// Valor que esta versão do SDK ainda não conhece.
            Unrecognized(String),
        }

        impl $name {
            /// O valor como a API o escreve.
            pub fn as_str(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)*
                    Self::Unrecognized(text) => text,
                }
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)*
                    _ => Self::Unrecognized(text.to_owned()),
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                <std::borrow::Cow<'de, str> as serde::Deserialize>::deserialize(deserializer)
                    .map(|text| Self::from(&*text))
            }
        }

        impl $crate::wire::ParamText for $name {
            fn param_text(&self) -> String {
                self.as_str().to_owned()
            }
        }
    };
}

/// Declara uma união marcada por um campo (`type`, `kind`, `step`...). Marca
/// desconhecida cai em `Unrecognized`, com o JSON recebido.
macro_rules! tagged_union {
    ($(#[$meta:meta])* pub enum $name:ident by $tag:literal { $($variant:ident($inner:ty) = $text:literal,)* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq)]
        #[non_exhaustive]
        #[allow(clippy::large_enum_variant)]
        pub enum $name {
            $(#[doc = concat!("`", $tag, "` = `", $text, "`")] $variant($inner),)*
            /// Forma que esta versão do SDK ainda não conhece.
            Unrecognized(serde_json::Value),
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let (tag, value) = match self {
                    $(Self::$variant(inner) => ($text, serde_json::to_value(inner)),)*
                    Self::Unrecognized(value) => return value.serialize(serializer),
                };
                $crate::wire::with_tag($tag, tag, value).map_err(serde::ser::Error::custom)?.serialize(serializer)
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
                match value.get($tag).and_then(serde_json::Value::as_str) {
                    $(Some($text) => serde_json::from_value(value).map(Self::$variant).map_err(serde::de::Error::custom),)*
                    _ => Ok(Self::Unrecognized(value)),
                }
            }
        }

        $(impl From<$inner> for $name {
            fn from(inner: $inner) -> Self {
                Self::$variant(inner)
            }
        })*
    };
}

pub(crate) use {string_enum, tagged_union};
