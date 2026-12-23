//! `serde` の `Serialize` / `Deserialize` derive を `macro_rules!` だけで実装する PoC。
//!
//! * `#[derive(Serialize, Deserialize)]` は `macro_derive` (RFC 3698) で実装する。
//!   helper attribute を宣言できないため `#[serde(...)]` は書けない。
//! * `#[serde_item(Serialize, Deserialize)]` は `macro_attr` (RFC 3697) で実装する。
//!   項目を書き換えられるので `#[serde(...)]` を読み取って取り除ける。
//! * `#[derive(Serialize, Deserialize)] #[serde_strip]` は両者の組み合わせ。
//!   derive は後ろの attribute macro より先に展開されるので、`#[serde(...)]` 付きの項目を読める。
//!   そのあと `#[serde_strip]` が元の項目から `#[serde(...)]` を取り除く。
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
    derive() ($($item:tt)*) => { $crate::__derive! { [Serialize] [] $($item)* } };
}

/// `#[derive(Deserialize)]`
#[macro_export]
macro_rules! Deserialize {
    derive() ($($item:tt)*) => { $crate::__derive! { [Deserialize] [] $($item)* } };
}

/// `#[serde(...)]` を使える入口。引数に `Serialize` / `Deserialize` を指定する。
#[macro_export]
macro_rules! serde_item {
    attr($($which:ident),* $(,)?) ($($item:tt)*) => {
        $crate::__attr! { emit [$($which)*] $($item)* }
    };
}

/// `#[derive(Serialize, Deserialize)]` の後ろに置き、`#[serde(...)]` を取り除く。
/// 属性の解析は derive 側が行う。
#[macro_export]
macro_rules! serde_strip {
    attr() ($(#[$($a:tt)*])* $v:vis $k:ident $($r:tt)*) => {
        $( $crate::__strip_order! { $($a)* } )*
        $crate::__attr! { strip [] $(#[$($a)*])* $v $k $($r)* }
    };
}
