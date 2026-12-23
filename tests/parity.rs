//! 同じ型定義を serde_derive とこのクレートの両方で derive し、挙動が一致することを確かめる。
#![feature(macro_derive, macro_attr, macro_metavar_expr)]
#![allow(dead_code)]

use serde_core::de::value::{Error as ValueError, MapDeserializer, SeqDeserializer, U32Deserializer};
use serde_core::de::{DeserializeOwned, IntoDeserializer};
use std::collections::BTreeMap;
use std::marker::PhantomData;

macro_rules! types {
    () => {
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Named { pub a: u32, pub b: String, pub c: Option<u8>, pub r#type: bool }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Newtype(pub u32);

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Tuple(pub u32, pub String);

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Unit;

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct One { pub a: u32 }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub enum Void {}

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub enum OneField { V { a: u32 }, W(u8, u8) }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Empty {}

        /// doc 付き
        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub enum Enum {
            /// doc 付き
            Unit,
            Newtype(u32),
            Tuple(u32, String, bool),
            Struct { x: u32, /** doc */ r#y: Option<String> },
            EmptyTuple(),
            EmptyStruct {},
        }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub enum Disc { A = 1, B = 10 }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Gen<'a, T: Clone + core::fmt::Debug, U = u8, const N: usize = 2>
        where
            U: Copy,
        {
            pub t: T,
            pub u: Vec<U>,
            pub p: PhantomData<&'a [u8; N]>,
        }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct GenTuple<T: Into<Option<u8>>>(pub T, pub u8) where T: Copy;

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub enum GenEnum<T, E: std::fmt::Debug> {
            Ok(T),
            Err { e: E },
            Both(T, E),
            Nothing,
        }

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        pub struct Nested { pub m: BTreeMap<String, Vec<Named>>, pub e: Vec<Enum> }
    };
}

mod proc_ {
    use super::*;
    use serde::{Deserialize, Serialize};
    types!();
}

mod decl {
    use super::*;
    use serde_declarative_derive_poc::{Deserialize, Serialize};
    types!();
}

/// JSON 入力に対する結果 (成功時の再シリアライズ、失敗時のエラー文) が完全に一致すること。
fn same<P, D>(input: &str)
where
    P: serde::Serialize + DeserializeOwned,
    D: serde::Serialize + DeserializeOwned,
{
    let run_p = serde_json::from_str::<P>(input).map(|v| serde_json::to_string(&v).unwrap());
    let run_d = serde_json::from_str::<D>(input).map(|v| serde_json::to_string(&v).unwrap());
    let show = |r: Result<String, serde_json::Error>| r.map_err(|e| e.to_string());
    assert_eq!(show(run_p), show(run_d), "input: {input}");
}

#[test]
fn named() {
    for i in [
        r#"{"a":1,"b":"x","c":2,"type":true}"#,
        r#"{"a":1,"b":"x","type":false}"#,
        r#"{"a":1,"b":"x","c":null,"type":false,"unknown":[1,{"z":2}]}"#,
        r#"{"a":1,"a":2,"b":"x","type":true}"#,
        r#"{"a":1,"type":true}"#,
        r#"{"a":"wrong"}"#,
        r#"[1,"x",null,true]"#,
        r#"[1,"x"]"#,
        r#"[]"#,
        "1",
    ] {
        same::<proc_::Named, decl::Named>(i);
    }
}

#[test]
fn tuple_like() {
    for i in ["1", "[1]", "[]", "\"x\"", "null"] {
        same::<proc_::Newtype, decl::Newtype>(i);
        same::<proc_::Unit, decl::Unit>(i);
    }
    for i in [r#"[1,"x"]"#, "[1]", "[]", "1"] {
        same::<proc_::Tuple, decl::Tuple>(i);
    }
    for i in ["{}", "[]", r#"{"x":1}"#, "1"] {
        same::<proc_::Empty, decl::Empty>(i);
    }
}

#[test]
fn enums() {
    for i in [
        r#""Unit""#,
        r#"{"Unit":null}"#,
        r#"{"Newtype":1}"#,
        r#"{"Tuple":[1,"x",true]}"#,
        r#"{"Tuple":[1,"x"]}"#,
        r#"{"Tuple":[]}"#,
        r#"{"Struct":{"x":1,"y":"s"}}"#,
        r#"{"Struct":{"x":1}}"#,
        r#"{"Struct":{"y":"s"}}"#,
        r#"{"Struct":[1,"s"]}"#,
        r#"{"Struct":[]}"#,
        r#"{"EmptyTuple":[]}"#,
        r#"{"EmptyStruct":{}}"#,
        r#""Nope""#,
        r#"{"Nope":1}"#,
        "1",
    ] {
        same::<proc_::Enum, decl::Enum>(i);
    }
    for i in [r#""A""#, r#""B""#, r#""C""#] {
        same::<proc_::Disc, decl::Disc>(i);
    }
}

#[test]
fn generics() {
    type P<'a> = proc_::Gen<'a, String, u16, 3>;
    type D<'a> = decl::Gen<'a, String, u16, 3>;
    for i in [
        r#"{"t":"x","u":[1,2],"p":null}"#,
        r#"{"t":"x","u":[1,2]}"#,
        r#"{"t":"x"}"#,
    ] {
        same::<P, D>(i);
    }
    same::<proc_::GenTuple<u8>, decl::GenTuple<u8>>("[1,2]");
    for i in [r#"{"Ok":1}"#, r#"{"Err":{"e":"x"}}"#, r#"{"Both":[1,"x"]}"#, r#""Nothing""#] {
        same::<proc_::GenEnum<u8, String>, decl::GenEnum<u8, String>>(i);
    }
}

#[test]
fn nested() {
    same::<proc_::Nested, decl::Nested>(
        r#"{"m":{"k":[{"a":1,"b":"x","type":true}]},"e":["Unit",{"Newtype":2}]}"#,
    );
}

/// JSON では通らない経路: 添字とバイト列でのフィールド・バリアント指定、空の seq。
#[test]
fn non_json_paths() {
    use serde_core::Deserialize as _;
    use serde_core::de::value::MapAccessDeserializer;

    fn check<P: std::fmt::Debug, D: std::fmt::Debug>(p: Result<P, ValueError>, d: Result<D, ValueError>) {
        let show = |s: String| s.replace("proc_::", "").replace("decl::", "");
        assert_eq!(show(format!("{p:?}")), show(format!("{d:?}")));
    }

    // バリアントの添字。範囲外はエラー文言まで比べる
    let idx = |i: u32| -> U32Deserializer<ValueError> { i.into_deserializer() };
    for i in [0, 1, 99] {
        check(proc_::Disc::deserialize(idx(i)), decl::Disc::deserialize(idx(i)));
    }
    // バリアントのバイト列
    for b in [&b"A"[..], b"B", b"nope", b"\xff"] {
        let de = || {
            let map = MapDeserializer::<_, ValueError>::new(std::iter::once((b, ())));
            MapAccessDeserializer::new(map)
        };
        check(proc_::Disc::deserialize(de()), decl::Disc::deserialize(de()));
    }
    // フィールドのバイト列
    for b in [&b"a"[..], b"nope"] {
        let de = || MapDeserializer::<_, ValueError>::new(std::iter::once((b, 7u32)));
        check(proc_::One::deserialize(de()), decl::One::deserialize(de()));
    }
    // フィールドの添字。範囲外のキーは無視される
    let entries = [vec![(0u64, 7u32)], vec![(9u64, 7u32), (0u64, 8u32)], vec![(9u64, 7u32)]];
    for e in entries {
        let de = || MapDeserializer::<_, ValueError>::new(e.clone().into_iter());
        check(proc_::One::deserialize(de()), decl::One::deserialize(de()));
    }
    // 単数形の `1 element`
    let empty = || SeqDeserializer::<_, ValueError>::new(std::iter::empty::<u32>());
    check(proc_::One::deserialize(empty()), decl::One::deserialize(empty()));
    check(proc_::Newtype::deserialize(empty()), decl::Newtype::deserialize(empty()));
}

#[test]
fn small_shapes() {
    for i in ["[]", r#"{"a":1}"#] {
        same::<proc_::One, decl::One>(i);
    }
    for i in [r#"{"V":[]}"#, r#"{"V":{"a":1}}"#, r#"{"W":[1]}"#] {
        same::<proc_::OneField, decl::OneField>(i);
    }
    for i in [r#""x""#, r#"{"x":1}"#] {
        let p = serde_json::from_str::<proc_::Void>(i).map_err(|e| e.to_string());
        let d = serde_json::from_str::<decl::Void>(i).map_err(|e| e.to_string());
        assert_eq!(p.unwrap_err(), d.unwrap_err());
    }
}

mod attr_proc {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    pub struct S<T> {
        #[serde(rename = "renamed")]
        pub a: u32,
        /// doc は残る
        #[serde(default)]
        pub b: Vec<T>,
        #[serde(skip)]
        pub c: u8,
        #[serde(rename = "dd", default)]
        pub d: String,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    pub enum E {
        #[serde(rename = "first")]
        A,
        #[serde(rename = "second")]
        B(u32),
        C { x: u8 },
    }
}

mod attr_decl {
    use serde_declarative_derive_poc::serde_item;

    #[serde_item(Serialize, Deserialize)]
    #[derive(Debug, PartialEq)]
    pub struct S<T> {
        #[serde(rename = "renamed")]
        pub a: u32,
        /// doc は残る
        #[serde(default)]
        pub b: Vec<T>,
        #[serde(skip)]
        pub c: u8,
        #[serde(rename = "dd", default)]
        pub d: String,
    }

    #[serde_item(Serialize, Deserialize)]
    #[derive(Debug, PartialEq)]
    pub enum E {
        #[serde(rename = "first")]
        A,
        #[serde(rename = "second")]
        B(u32),
        C { x: u8 },
    }
}

mod attr_strip {
    use serde_declarative_derive_poc::{Deserialize, Serialize, serde_strip};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde_strip]
    pub struct S<T> {
        #[serde(rename = "renamed")]
        pub a: u32,
        /// doc は残る
        #[serde(default)]
        pub b: Vec<T>,
        #[serde(skip)]
        pub c: u8,
        #[serde(rename = "dd", default)]
        pub d: String,
    }

    // パス付きで書いても見分けられること
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde_declarative_derive_poc::serde_strip]
    pub enum E {
        #[serde(rename = "first")]
        A,
        #[serde(rename = "second")]
        B(u32),
        C { x: u8 },
    }
}

#[test]
fn attributes() {
    for i in [
        r#"{"renamed":1,"b":[1],"dd":"x"}"#,
        r#"{"renamed":1}"#,
        r#"{"a":1}"#,
        r#"{"renamed":1,"c":9}"#,
        r#"[1,[2],"x"]"#,
        "[1]",
        "[]",
    ] {
        same::<attr_proc::S<u8>, attr_decl::S<u8>>(i);
        same::<attr_proc::S<u8>, attr_strip::S<u8>>(i);
    }
    for i in [r#""first""#, r#"{"second":1}"#, r#""A""#, r#"{"C":{"x":1}}"#] {
        same::<attr_proc::E, attr_decl::E>(i);
        same::<attr_proc::E, attr_strip::E>(i);
    }
}
