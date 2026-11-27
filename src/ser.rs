//! `Serialize` の生成器。

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_impl {
    (($n:ident [$($ig:tt)*] [$($tg:tt)*] [$($wh:tt)*] [$($tp:ident)*]) $($body:tt)*) => {
        $crate::__wrap! {
            #[automatically_derived]
            impl<$($ig)*> _serde::Serialize for $n<$($tg)*>
            where $($wh)* $($tp: _serde::Serialize,)*
            {
                fn serialize<__S>(&self, __serializer: __S) -> _p::Result<__S::Ok, __S::Error>
                where __S: _serde::Serializer,
                {
                    $crate::__ser_fn_body! { self __serializer $($body)* }
                }
            }
        }
    };
}

/// `self` と `__serializer` は呼び出し元の文脈の識別子を受け取る必要がある。
#[doc(hidden)]
#[macro_export]
macro_rules! __ser_fn_body {
    ($self:ident $s:ident named $n:ident [$(($f:ident $name:tt $t:tt $d:tt $r:tt))*]) => {{
        let mut __serde_state =
            _serde::Serializer::serialize_struct($s, stringify!($n), ${count($f)})?;
        $(
            _serde::ser::SerializeStruct::serialize_field(
                &mut __serde_state, const { _p::unraw($name) }, &$self.$f)?;
        )*
        _serde::ser::SerializeStruct::end(__serde_state)
    }};
    ($self:ident $s:ident newtype $n:ident) => {
        _serde::Serializer::serialize_newtype_struct($s, stringify!($n), &$self.0)
    };
    ($self:ident $s:ident tuple $n:ident [$($t:tt)*]) => {{
        let mut __serde_state =
            _serde::Serializer::serialize_tuple_struct($s, stringify!($n), ${count($t)})?;
        $(
            ${ignore($t)}
            _serde::ser::SerializeTupleStruct::serialize_field(
                &mut __serde_state, &$self.${index()})?;
        )*
        _serde::ser::SerializeTupleStruct::end(__serde_state)
    }};
    ($self:ident $s:ident unit $n:ident) => {
        _serde::Serializer::serialize_unit_struct($s, stringify!($n))
    };
    ($self:ident $s:ident enum $n:ident [$(($v:ident $name:tt $pl:tt))*] $binds:tt) => {
        match *$self {
            $(
                $crate::__ser_pat!(Self::$v $pl $binds) =>
                    $crate::__ser_arm!($s $n ${index()} $name $pl $binds),
            )*
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_named {
    (($n:ident $($g:tt)*) $fields:tt) => {
        $crate::__ser_impl! { ($n $($g)*) named $n $fields }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_newtype {
    (($n:ident $($g:tt)*)) => { $crate::__ser_impl! { ($n $($g)*) newtype $n } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_tuple {
    (($n:ident $($g:tt)*) $ts:tt) => { $crate::__ser_impl! { ($n $($g)*) tuple $n $ts } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_unit {
    (($n:ident $($g:tt)*)) => { $crate::__ser_impl! { ($n $($g)*) unit $n } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_enum {
    (($n:ident $($g:tt)*) $vs:tt $binds:tt) => {
        $crate::__ser_impl! { ($n $($g)*) enum $n $vs $binds }
    };
}

/// バリアントのパターン。match のアームはマクロにできないので、パターンと式を別々に展開する。
#[doc(hidden)]
#[macro_export]
macro_rules! __ser_pat {
    ($($p:ident)::+ [] $b:tt) => { $($p)::+ };
    ($($p:ident)::+ [( $(#[$a:meta])* $t:ty $(,)? )] [$b0:ident $($b:ident)*]) => {
        $($p)::+(ref $b0)
    };
    ($($p:ident)::+ [( $($ts:tt)* )] $b:tt) => {
        $crate::__ser_pat!(@zip [$($p)::+] [] [$($ts)*] $b)
    };
    ($($p:ident)::+ [{ $( $(#[$a:meta])* $f:ident : $t:ty ),* $(,)? }] $b:tt) => {
        $($p)::+ { $(ref $f),* }
    };
    (@zip [$($p:tt)*] [$($acc:tt)*] [] $b:tt) => { $($p)*($($acc)*) };
    (@zip $p:tt [$($acc:tt)*] [$(#[$a:meta])* $t:ty $(, $($ts:tt)*)?] [$b0:ident $($b:ident)*]) => {
        $crate::__ser_pat!(@zip $p [$($acc)* ref $b0,] [$($($ts)*)?] [$($b)*])
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __ser_arm {
    ($s:ident $n:ident $i:tt $name:tt [] $b:tt) => {
        _serde::Serializer::serialize_unit_variant(
            $s, stringify!($n), $i, const { _p::unraw($name) })
    };
    ($s:ident $n:ident $i:tt $name:tt [( $(#[$a:meta])* $t:ty $(,)? )] [$b0:ident $($b:ident)*]) => {
        _serde::Serializer::serialize_newtype_variant(
            $s, stringify!($n), $i, const { _p::unraw($name) }, $b0)
    };
    ($s:ident $n:ident $i:tt $name:tt [( $($ts:tt)* )] $b:tt) => {
        $crate::__ser_arm!(@zip $s $n $i $name [] [$($ts)*] $b)
    };
    ($s:ident $n:ident $i:tt $name:tt [{ $( $(#[$a:meta])* $f:ident : $t:ty ),* $(,)? }] $b:tt) => {{
        let mut __serde_state = _serde::Serializer::serialize_struct_variant(
            $s, stringify!($n), $i, const { _p::unraw($name) }, ${count($f)})?;
        $(
            _serde::ser::SerializeStructVariant::serialize_field(
                &mut __serde_state, const { _p::unraw(stringify!($f)) }, $f)?;
        )*
        _serde::ser::SerializeStructVariant::end(__serde_state)
    }};
    (@zip $s:ident $n:ident $i:tt $name:tt [$($acc:ident)*] [] $b:tt) => {{
        let mut __serde_state = _serde::Serializer::serialize_tuple_variant(
            $s, stringify!($n), $i, const { _p::unraw($name) }, ${count($acc)})?;
        $(
            _serde::ser::SerializeTupleVariant::serialize_field(&mut __serde_state, $acc)?;
        )*
        _serde::ser::SerializeTupleVariant::end(__serde_state)
    }};
    (@zip $s:ident $n:ident $i:tt $name:tt [$($acc:ident)*]
        [$(#[$a:meta])* $t:ty $(, $($ts:tt)*)?] [$b0:ident $($b:ident)*]) => {
        $crate::__ser_arm!(@zip $s $n $i $name [$($acc)* $b0] [$($($ts)*)?] [$($b)*])
    };
}
