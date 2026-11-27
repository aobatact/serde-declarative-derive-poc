//! マクロ展開先から参照する実行時サポート。
pub use core::default::Default;
pub use core::fmt::{self, Formatter};
pub use core::marker::PhantomData;
pub use core::option::Option::{self, None, Some};
pub use core::result::Result::{self, Err, Ok};
pub use serde_core as serde;

use serde_core::de::{self, Deserialize, Deserializer, Visitor};
use std::borrow::Cow;

/// `stringify!(r#type)` の `r#` を取り除く。`macro_rules!` は raw identifier を判別できない。
pub const fn unraw(s: &'static str) -> &'static str {
    match s.as_bytes() {
        [b'r', b'#', rest @ ..] => match core::str::from_utf8(rest) {
            Ok(s) => s,
            Err(_) => panic!("invalid identifier"),
        },
        _ => s,
    }
}

pub fn from_utf8_lossy(bytes: &[u8]) -> Cow<'_, str> {
    String::from_utf8_lossy(bytes)
}

/// `serde::__private::de::missing_field` 相当。
/// serde の非公開 API なので、`serde_core` だけに依存するために写している。
/// `Option<T>` のフィールドはここで `None` になる。
pub fn missing_field<'de, V, E>(field: &'static str) -> Result<V, E>
where
    V: Deserialize<'de>,
    E: de::Error,
{
    struct MissingFieldDeserializer<E>(&'static str, PhantomData<E>);

    impl<'de, E: de::Error> Deserializer<'de> for MissingFieldDeserializer<E> {
        type Error = E;

        fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, E> {
            Err(de::Error::missing_field(self.0))
        }

        fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, E> {
            visitor.visit_none()
        }

        serde_core::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple tuple_struct
            map struct enum identifier ignored_any
        }
    }

    V::deserialize(MissingFieldDeserializer(field, PhantomData))
}
