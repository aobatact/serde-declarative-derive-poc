//! `Deserialize` の生成器。
//!
//! 項目名 (`__Field`, `__Visitor`, `FIELDS` など) は `macro_rules!` の衛生化の対象外なので、
//! 別のマクロが定義したものを名前で参照できる。ローカル変数は対象なので引数で受け渡す。

#[doc(hidden)]
#[macro_export]
macro_rules! __de_impl {
    (($n:ident [$($ig:tt)*] [$($tg:tt)*] [$($wh:tt)*] [$($tp:ident)*]) $d:ident => $($body:tt)*) => {
        $crate::__wrap! {
            #[automatically_derived]
            impl<'de, $($ig)*> _serde::Deserialize<'de> for $n<$($tg)*>
            where $($wh)* $($tp: _serde::Deserialize<'de>,)*
            {
                fn deserialize<__D>($d: __D) -> _p::Result<Self, __D::Error>
                where __D: _serde::Deserializer<'de>,
                {
                    $($body)*
                }
            }
        }
    };
}

/// `__Visitor` の定義。`$($m)*` に visit_* メソッドを渡す。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_visitor {
    (($n:ident [$($ig:tt)*] [$($tg:tt)*] [$($wh:tt)*] [$($tp:ident)*]) [$($exp:tt)*] $($m:tt)*) => {
        #[doc(hidden)]
        struct __Visitor<'de, $($ig)*>
        where $($wh)* $($tp: _serde::Deserialize<'de>,)*
        {
            marker: _p::PhantomData<$n<$($tg)*>>,
            lifetime: _p::PhantomData<&'de ()>,
        }

        #[automatically_derived]
        impl<'de, $($ig)*> _serde::de::Visitor<'de> for __Visitor<'de, $($tg)*>
        where $($wh)* $($tp: _serde::Deserialize<'de>,)*
        {
            type Value = $n<$($tg)*>;

            fn expecting(&self, __formatter: &mut _p::Formatter) -> _p::fmt::Result {
                _p::Formatter::write_str(__formatter, concat!($($exp)*))
            }

            $($m)*
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_new_visitor {
    (($n:ident $ig:tt [$($tg:tt)*] $wh:tt $tp:tt)) => {
        __Visitor {
            marker: _p::PhantomData::<$n<$($tg)*>>,
            lifetime: _p::PhantomData,
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __expected {
    ([$($exp:tt)*] 1) => { concat!($($exp)*, " with 1 element") };
    ([$($exp:tt)*] $c:literal) => { concat!($($exp)*, " with ", $c, " elements") };
}

/// 名前の定数。バイト列のパターンを文字列から作るには定数を経由するしかない。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_names {
    ($(($f:ident $name:tt))*) => {
        struct __Names;
        impl __Names { $(const $f: &'static str = _p::unraw($name);)* }
        struct __Bytes;
        impl __Bytes { $(const $f: &'static [u8] = __Names::$f.as_bytes();)* }
    };
}

/// フィールド識別子: 未知のキーは `__ignore` になる。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_field_ident {
    ($(($f:ident $name:tt))*) => {
        $crate::__de_names! { $(($f $name))* }

        #[doc(hidden)]
        enum __Field { $($f,)* __ignore }

        #[doc(hidden)]
        struct __FieldVisitor;

        #[automatically_derived]
        impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
            type Value = __Field;

            fn expecting(&self, __formatter: &mut _p::Formatter) -> _p::fmt::Result {
                _p::Formatter::write_str(__formatter, "field identifier")
            }

            fn visit_u64<__E>(self, __value: u64) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(${index()} => _p::Ok(__Field::$f),)*
                    _ => _p::Ok(__Field::__ignore),
                }
            }

            fn visit_str<__E>(self, __value: &str) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(__Names::$f => _p::Ok(__Field::$f),)*
                    _ => _p::Ok(__Field::__ignore),
                }
            }

            fn visit_bytes<__E>(self, __value: &[u8]) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(__Bytes::$f => _p::Ok(__Field::$f),)*
                    _ => _p::Ok(__Field::__ignore),
                }
            }
        }

        $crate::__de_ident_impl! {}
    };
}

/// バリアント識別子: 未知の名前はエラーになる。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_variant_ident {
    ($(($v:ident $name:tt))*) => {
        $crate::__de_names! { $(($v $name))* }

        #[doc(hidden)]
        enum __Field { $($v,)* }

        #[doc(hidden)]
        struct __FieldVisitor;

        #[doc(hidden)]
        const VARIANTS: &'static [&'static str] = &[$(__Names::$v),*];

        #[automatically_derived]
        impl<'de> _serde::de::Visitor<'de> for __FieldVisitor {
            type Value = __Field;

            fn expecting(&self, __formatter: &mut _p::Formatter) -> _p::fmt::Result {
                _p::Formatter::write_str(__formatter, "variant identifier")
            }

            fn visit_u64<__E>(self, __value: u64) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(${index()} => _p::Ok(__Field::$v),)*
                    _ => _p::Err(_serde::de::Error::invalid_value(
                        _serde::de::Unexpected::Unsigned(__value),
                        &concat!("variant index 0 <= i < ", ${count($v)}),
                    )),
                }
            }

            fn visit_str<__E>(self, __value: &str) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(__Names::$v => _p::Ok(__Field::$v),)*
                    _ => _p::Err(_serde::de::Error::unknown_variant(__value, VARIANTS)),
                }
            }

            fn visit_bytes<__E>(self, __value: &[u8]) -> _p::Result<Self::Value, __E>
            where __E: _serde::de::Error,
            {
                match __value {
                    $(__Bytes::$v => _p::Ok(__Field::$v),)*
                    _ => {
                        let __value = &_p::from_utf8_lossy(__value);
                        _p::Err(_serde::de::Error::unknown_variant(__value, VARIANTS))
                    }
                }
            }
        }

        $crate::__de_ident_impl! {}
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_ident_impl {
    () => {
        #[automatically_derived]
        impl<'de> _serde::Deserialize<'de> for __Field {
            #[inline]
            fn deserialize<__D>(__deserializer: __D) -> _p::Result<Self, __D::Error>
            where __D: _serde::Deserializer<'de>,
            {
                _serde::Deserializer::deserialize_identifier(__deserializer, __FieldVisitor)
            }
        }
    };
}

/// 名前付きフィールドの Visitor 一式。struct と struct バリアントで共用する。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_named_items {
    ($c:tt [$($ctor:tt)+] $exp:tt
     [$(($f:ident $name:tt $t:tt [$($dflt:tt)?] [$($req:tt)?]))*] [$($sk:ident)*]) => {
        $crate::__de_field_ident! { $(($f $name))* }

        #[doc(hidden)]
        const FIELDS: &'static [&'static str] = &[$(__Names::$f),*];

        $crate::__de_visitor! { $c $exp
            #[inline]
            fn visit_seq<__A>(self, mut __seq: __A) -> _p::Result<Self::Value, __A::Error>
            where __A: _serde::de::SeqAccess<'de>,
            {
                const __EXPECTED: &'static str = $crate::__expected!($exp ${count($f)});
                $(
                    let $f = match _serde::de::SeqAccess::next_element::<$t>(&mut __seq)? {
                        _p::Some(__value) => __value,
                        _p::None => {
                            $(${ignore($dflt)} _p::Default::default())?
                            $(${ignore($req)}
                                return _p::Err(_serde::de::Error::invalid_length(
                                    ${index(1)},
                                    &__EXPECTED,
                                ))
                            )?
                        }
                    };
                )*
                _p::Ok($($ctor)+ { $($f,)* $($sk: _p::Default::default(),)* })
            }

            #[inline]
            fn visit_map<__A>(self, mut __map: __A) -> _p::Result<Self::Value, __A::Error>
            where __A: _serde::de::MapAccess<'de>,
            {
                $(let mut $f: _p::Option<$t> = _p::None;)*
                while let _p::Some(__key) =
                    _serde::de::MapAccess::next_key::<__Field>(&mut __map)?
                {
                    match __key {
                        $(
                            __Field::$f => {
                                if _p::Option::is_some(&$f) {
                                    return _p::Err(
                                        <__A::Error as _serde::de::Error>::duplicate_field(
                                            __Names::$f,
                                        ),
                                    );
                                }
                                $f = _p::Some(
                                    _serde::de::MapAccess::next_value::<$t>(&mut __map)?,
                                );
                            }
                        )*
                        _ => {
                            let _ = _serde::de::MapAccess::next_value::<_serde::de::IgnoredAny>(
                                &mut __map,
                            )?;
                        }
                    }
                }
                $(
                    let $f = match $f {
                        _p::Some($f) => $f,
                        _p::None => {
                            $(${ignore($dflt)} _p::Default::default())?
                            $(${ignore($req)} $crate::__private::missing_field(__Names::$f)?)?
                        }
                    };
                )*
                _p::Ok($($ctor)+ { $($f,)* $($sk: _p::Default::default(),)* })
            }
        }
    };
}

/// 順序付きフィールドの `visit_seq`。tuple struct と tuple バリアントで共用する。
#[doc(hidden)]
#[macro_export]
macro_rules! __de_visit_seq {
    ([$($ctor:tt)+] $exp:tt [$($t:tt)*]) => {
        #[inline]
        fn visit_seq<__A>(self, mut __seq: __A) -> _p::Result<Self::Value, __A::Error>
        where __A: _serde::de::SeqAccess<'de>,
        {
            const __EXPECTED: &'static str = $crate::__expected!($exp ${count($t)});
            _p::Ok($($ctor)+($(
                match _serde::de::SeqAccess::next_element::<$t>(&mut __seq)? {
                    _p::Some(__value) => __value,
                    _p::None => return _p::Err(_serde::de::Error::invalid_length(
                        ${index()},
                        &__EXPECTED,
                    )),
                },
            )*))
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_named {
    (($n:ident $($g:tt)*) $de:tt $sk:tt) => {
        $crate::__de_impl! { ($n $($g)*) __deserializer =>
            $crate::__de_named_items! { ($n $($g)*) [$n] ["struct ", stringify!($n)] $de $sk }
            _serde::Deserializer::deserialize_struct(
                __deserializer,
                stringify!($n),
                FIELDS,
                $crate::__de_new_visitor!(($n $($g)*)),
            )
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_newtype {
    (($n:ident $($g:tt)*) $t:tt) => {
        $crate::__de_impl! { ($n $($g)*) __deserializer =>
            $crate::__de_visitor! { ($n $($g)*) ["tuple struct ", stringify!($n)]
                #[inline]
                fn visit_newtype_struct<__E>(self, __e: __E) -> _p::Result<Self::Value, __E::Error>
                where __E: _serde::Deserializer<'de>,
                {
                    let __field0: $t = <$t as _serde::Deserialize>::deserialize(__e)?;
                    _p::Ok($n(__field0))
                }

                $crate::__de_visit_seq! { [$n] ["tuple struct ", stringify!($n)] [$t] }
            }
            _serde::Deserializer::deserialize_newtype_struct(
                __deserializer,
                stringify!($n),
                $crate::__de_new_visitor!(($n $($g)*)),
            )
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_tuple {
    (($n:ident $($g:tt)*) [$($t:tt)*]) => {
        $crate::__de_impl! { ($n $($g)*) __deserializer =>
            $crate::__de_visitor! { ($n $($g)*) ["tuple struct ", stringify!($n)]
                $crate::__de_visit_seq! { [$n] ["tuple struct ", stringify!($n)] [$($t)*] }
            }
            _serde::Deserializer::deserialize_tuple_struct(
                __deserializer,
                stringify!($n),
                ${count($t)},
                $crate::__de_new_visitor!(($n $($g)*)),
            )
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_unit {
    (($n:ident $($g:tt)*)) => {
        $crate::__de_impl! { ($n $($g)*) __deserializer =>
            $crate::__de_visitor! { ($n $($g)*) ["unit struct ", stringify!($n)]
                #[inline]
                fn visit_unit<__E>(self) -> _p::Result<Self::Value, __E>
                where __E: _serde::de::Error,
                {
                    _p::Ok($n)
                }
            }
            _serde::Deserializer::deserialize_unit_struct(
                __deserializer,
                stringify!($n),
                $crate::__de_new_visitor!(($n $($g)*)),
            )
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_enum {
    (($n:ident $ig:tt $tg:tt $wh:tt $tp:tt) [$(($v:ident $name:tt $pl:tt))*]) => {
        $crate::__de_impl! { ($n $ig $tg $wh $tp) __deserializer =>
            $crate::__de_variant_ident! { $(($v $name))* }

            $crate::__de_visitor! { ($n $ig $tg $wh $tp) ["enum ", stringify!($n)]
                fn visit_enum<__A>(self, __data: __A) -> _p::Result<Self::Value, __A::Error>
                where __A: _serde::de::EnumAccess<'de>,
                {
                    match _serde::de::EnumAccess::variant::<__Field>(__data) {
                        $(
                            _p::Ok((__Field::$v, __variant)) =>
                                $crate::__de_arm!(__variant ($n $ig $tg $wh $tp) $n $v $pl),
                        )*
                        _p::Err(__err) => _p::Err(__err),
                    }
                }
            }

            _serde::Deserializer::deserialize_enum(
                __deserializer,
                stringify!($n),
                VARIANTS,
                $crate::__de_new_visitor!(($n $ig $tg $wh $tp)),
            )
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __de_arm {
    ($va:ident $c:tt $n:ident $v:ident []) => {{
        _serde::de::VariantAccess::unit_variant($va)?;
        _p::Ok($n::$v)
    }};
    ($va:ident $c:tt $n:ident $v:ident [( $(#[$a:meta])* $t:ty $(,)? )]) => {
        _p::Result::map(_serde::de::VariantAccess::newtype_variant::<$t>($va), $n::$v)
    };
    ($va:ident $c:tt $n:ident $v:ident [( $( $(#[$a:meta])* $t:ty ),* $(,)? )]) => {{
        $crate::__de_visitor! {
            $c ["tuple variant ", stringify!($n), "::", stringify!($v)]
            $crate::__de_visit_seq! {
                [$n::$v] ["tuple variant ", stringify!($n), "::", stringify!($v)] [$($t)*]
            }
        }
        _serde::de::VariantAccess::tuple_variant($va, ${count($t)}, $crate::__de_new_visitor!($c))
    }};
    ($va:ident $c:tt $n:ident $v:ident [{ $( $(#[$a:meta])* $f:ident : $t:ty ),* $(,)? }]) => {{
        $crate::__de_named_items! {
            $c [$n::$v] ["struct variant ", stringify!($n), "::", stringify!($v)]
            [$(($f (stringify!($f)) $t [] [x]))*] []
        }
        _serde::de::VariantAccess::struct_variant($va, FIELDS, $crate::__de_new_visitor!($c))
    }};
}
