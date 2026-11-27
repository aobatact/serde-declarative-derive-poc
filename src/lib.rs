//! `serde` の `Serialize` / `Deserialize` derive を `macro_rules!` だけで実装する PoC。
//!
//! * `#[derive(Serialize, Deserialize)]` は `macro_derive` (RFC 3698) で実装する。
//!   helper attribute を宣言できないため `#[serde(...)]` は書けない。
//! * `#[serde_item(Serialize, Deserialize)]` は `macro_attr` (RFC 3697) で実装する。
//!   項目を書き換えられるので `#[serde(...)]` を読み取って取り除ける。
//!
//! どちらも同じ生成器に流れ、生成コードは serde_derive の出力に揃えてある。
#![feature(macro_derive, macro_attr, macro_metavar_expr)]

pub use serde_core::{Deserialize, Serialize};

mod attr;
mod de;
mod parse;
mod ser;

#[doc(hidden)]
pub mod __private;

/// `#[derive(Serialize)]`
#[macro_export]
macro_rules! Serialize {
    derive() ($($item:tt)*) => { $crate::__item! { [Serialize] [] $($item)* } };
}

/// `#[derive(Deserialize)]`
#[macro_export]
macro_rules! Deserialize {
    derive() ($($item:tt)*) => { $crate::__item! { [Deserialize] [] $($item)* } };
}

/// `#[serde(...)]` を使える入口。引数に `Serialize` / `Deserialize` を指定する。
#[macro_export]
macro_rules! serde_item {
    attr($($which:ident),* $(,)?) ($($item:tt)*) => {
        $crate::__attr! { [$($which)*] $($item)* }
    };
}
