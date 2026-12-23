//! 入力項目を解析し、生成器へ渡す正規形に直す。
//!
//! 正規形:
//! * 文脈 `$c` : `(Name [impl 用ジェネリクス] [型引数] [where 句] [型パラメータ名])`
//! * フィールド : `(ident (名前の式) 型 [default なら x] [必須なら x])`
//! * バリアント : `(Ident (名前の式) [ペイロード])`

/// 生成器を一式まとめて `const _` に包む。
#[doc(hidden)]
#[macro_export]
macro_rules! __wrap {
    ($($body:tt)*) => {
        #[doc(hidden)]
        #[allow(
            non_upper_case_globals, non_camel_case_types, unused_attributes,
            unused_qualifications, unused_mut, unused_variables, unused_parens,
            dead_code, clippy::absolute_paths
        )]
        const _: () = {
            use $crate::__private as _p;
            use $crate::__private::serde as _serde;
            $($body)*
        };
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __item {
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis struct $n:ident { $($b:tt)* }) => {
        $crate::__named_body! { $w $l ($n [] [] [] []) $($b)* }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis struct $n:ident ( $($b:tt)* ) ;) => {
        $crate::__tuple_body! { $w ($n [] [] [] []) $($b)* }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis struct $n:ident ;) => {
        $crate::__emit! { $w (unit ($n [] [] [] [])) }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis enum $n:ident { $($b:tt)* }) => {
        $crate::__enum_body! { $w $l ($n [] [] [] []) $($b)* }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis $k:ident $n:ident < $($r:tt)*) => {
        $crate::__generics! { @p ($w $l $k $n) [] [] [] $($r)* }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis $k:ident $n:ident where $($r:tt)*) => {
        $crate::__generics! { @wh ($w $l $k $n) [] [] [] [] [] $($r)* }
    };
    ($w:tt $l:tt $(#[$($a:tt)*])* $v:vis union $($r:tt)*) => {
        compile_error!("union is not supported");
    };
}

/// ジェネリクス部の tt-muncher。深さは `<...>` 内のトークン数に比例する。
#[doc(hidden)]
#[macro_export]
macro_rules! __generics {
    // パラメータの先頭
    (@p $x:tt $ig:tt $tg:tt $tp:tt > $($r:tt)*) => {
        $crate::__generics! { @w $x $ig $tg $tp $($r)* }
    };
    (@p $x:tt [$($ig:tt)*] [$($tg:tt)*] $tp:tt const $c:ident : $t:ty , $($r:tt)*) => {
        $crate::__generics! { @p $x [$($ig)* const $c: $t,] [$($tg)* $c,] $tp $($r)* }
    };
    (@p $x:tt [$($ig:tt)*] [$($tg:tt)*] $tp:tt const $c:ident : $t:ty > $($r:tt)*) => {
        $crate::__generics! { @w $x [$($ig)* const $c: $t,] [$($tg)* $c,] $tp $($r)* }
    };
    (@p $x:tt [$($ig:tt)*] [$($tg:tt)*] $tp:tt const $c:ident : $t:ty = $d:tt $($r:tt)*) => {
        $crate::__generics! { @d $x [$($ig)* const $c: $t] [$($tg)* $c,] $tp [] $($r)* }
    };
    (@p $x:tt [$($ig:tt)*] [$($tg:tt)*] $tp:tt $l:lifetime $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* $l] [$($tg)* $l,] $tp [] $($r)* }
    };
    (@p $x:tt [$($ig:tt)*] [$($tg:tt)*] [$($tp:tt)*] $t:ident $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* $t] [$($tg)* $t,] [$($tp)* $t] [] $($r)* }
    };
    // 境界。`[..]` は `<` のネスト深さ
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [] , $($r:tt)*) => {
        $crate::__generics! { @p $x [$($ig)* ,] $tg $tp $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [] > $($r:tt)*) => {
        $crate::__generics! { @w $x [$($ig)* ,] $tg $tp $($r)* }
    };
    (@b $x:tt $ig:tt $tg:tt $tp:tt [] = $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp [] $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [$($d:tt)*] < $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* <] $tg $tp [x $($d)*] $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [$h:tt $($d:tt)*] > $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* >] $tg $tp [$($d)*] $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [$h:tt] >> $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* >] $tg $tp [] > $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt [$h:tt $i:tt $($d:tt)*] >> $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* >>] $tg $tp [$($d)*] $($r)* }
    };
    (@b $x:tt [$($ig:tt)*] $tg:tt $tp:tt $d:tt $t:tt $($r:tt)*) => {
        $crate::__generics! { @b $x [$($ig)* $t] $tg $tp $d $($r)* }
    };
    // デフォルト値は impl に持ち込めないので読み捨てる
    (@d $x:tt [$($ig:tt)*] $tg:tt $tp:tt [] , $($r:tt)*) => {
        $crate::__generics! { @p $x [$($ig)* ,] $tg $tp $($r)* }
    };
    (@d $x:tt [$($ig:tt)*] $tg:tt $tp:tt [] > $($r:tt)*) => {
        $crate::__generics! { @w $x [$($ig)* ,] $tg $tp $($r)* }
    };
    (@d $x:tt $ig:tt $tg:tt $tp:tt [$($d:tt)*] < $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp [x $($d)*] $($r)* }
    };
    (@d $x:tt $ig:tt $tg:tt $tp:tt [$h:tt $($d:tt)*] > $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp [$($d)*] $($r)* }
    };
    (@d $x:tt $ig:tt $tg:tt $tp:tt [$h:tt] >> $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp [] > $($r)* }
    };
    (@d $x:tt $ig:tt $tg:tt $tp:tt [$h:tt $i:tt $($d:tt)*] >> $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp [$($d)*] $($r)* }
    };
    (@d $x:tt $ig:tt $tg:tt $tp:tt $d:tt $t:tt $($r:tt)*) => {
        $crate::__generics! { @d $x $ig $tg $tp $d $($r)* }
    };
    // ジェネリクスの後ろ
    (@w $x:tt $ig:tt $tg:tt $tp:tt where $($r:tt)*) => {
        $crate::__generics! { @wh $x $ig $tg $tp [] [] $($r)* }
    };
    (@w $x:tt $ig:tt $tg:tt $tp:tt $b:tt where $($r:tt)*) => {
        $crate::__generics! { @wh $x $ig $tg $tp $b [] $($r)* }
    };
    (@w $x:tt $ig:tt $tg:tt $tp:tt ;) => {
        $crate::__generics! { @f $x $ig $tg [] $tp ; }
    };
    (@w $x:tt $ig:tt $tg:tt $tp:tt $b:tt $(;)?) => {
        $crate::__generics! { @f $x $ig $tg [] $tp $b }
    };
    // where 句。`$b` は tuple 本体。無ければ `[]`
    (@wh $x:tt $ig:tt $tg:tt $tp:tt [] [$($wh:tt)*] , { $($body:tt)* }) => {
        $crate::__generics! { @f $x $ig $tg [$($wh)* ,] $tp { $($body)* } }
    };
    (@wh $x:tt $ig:tt $tg:tt $tp:tt [] [$($wh:tt)*] { $($body:tt)* }) => {
        $crate::__generics! { @f $x $ig $tg [$($wh)* ,] $tp { $($body)* } }
    };
    (@wh $x:tt $ig:tt $tg:tt $tp:tt [] [$($wh:tt)*] $(,)? ;) => {
        $crate::__generics! { @f $x $ig $tg [$($wh)* ,] $tp ; }
    };
    (@wh $x:tt $ig:tt $tg:tt $tp:tt $b:tt [$($wh:tt)*] , ;) => {
        $crate::__generics! { @f $x $ig $tg [$($wh)* ,] $tp $b }
    };
    (@wh $x:tt $ig:tt $tg:tt $tp:tt $b:tt [$($wh:tt)*] ;) => {
        $crate::__generics! { @f $x $ig $tg [$($wh)* ,] $tp $b }
    };
    (@wh $x:tt $ig:tt $tg:tt $tp:tt $b:tt [$($wh:tt)*] $t:tt $($r:tt)*) => {
        $crate::__generics! { @wh $x $ig $tg $tp $b [$($wh)* $t] $($r)* }
    };
    // 本体へ
    (@f ($w:tt $l:tt struct $n:ident) $ig:tt $tg:tt $wh:tt $tp:tt { $($b:tt)* }) => {
        $crate::__named_body! { $w $l ($n $ig $tg $wh $tp) $($b)* }
    };
    (@f ($w:tt $l:tt struct $n:ident) $ig:tt $tg:tt $wh:tt $tp:tt ( $($b:tt)* )) => {
        $crate::__tuple_body! { $w ($n $ig $tg $wh $tp) $($b)* }
    };
    (@f ($w:tt $l:tt struct $n:ident) $ig:tt $tg:tt $wh:tt $tp:tt ;) => {
        $crate::__emit! { $w (unit ($n $ig $tg $wh $tp)) }
    };
    (@f ($w:tt $l:tt enum $n:ident) $ig:tt $tg:tt $wh:tt $tp:tt { $($b:tt)* }) => {
        $crate::__enum_body! { $w $l ($n $ig $tg $wh $tp) $($b)* }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __named_body {
    // serde_item 経由: 正規形はすでにできている
    ($w:tt [$ser:tt $de:tt $sk:tt] $c:tt $($ignored:tt)*) => {
        $crate::__emit! { $w (named $c $ser $de $sk) }
    };
    // derive 経由: 再帰なしで正規形を作る
    ($w:tt [] $c:tt $( $(#[$($fa:tt)*])* $fv:vis $f:ident : $t:ty ),* $(,)?) => {
        $($( $crate::__no_serde! { $($fa)* } )*)*
        $crate::__emit! {
            $w (named $c
            [$(($f (stringify!($f)) $t [] [x]))*]
            [$(($f (stringify!($f)) $t [] [x]))*]
            [])
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __tuple_body {
    ($w:tt $c:tt $(#[$($fa:tt)*])* $fv:vis $t:ty $(,)?) => {
        $crate::__emit! { $w (newtype $c $t) }
    };
    ($w:tt $c:tt $( $(#[$($fa:tt)*])* $fv:vis $t:ty ),* $(,)?) => {
        $crate::__emit! { $w (tuple $c [$($t)*]) }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __enum_body {
    ($w:tt [$nv:tt] $c:tt $($ignored:tt)*) => {
        $crate::__emit! { $w (enum $c $nv) }
    };
    ($w:tt [] $c:tt
        $( $(#[$($va:tt)*])* $v:ident
           $( ( $($tu:tt)* ) )? $( { $($st:tt)* } )? $(= $d:expr)? ),* $(,)?) => {
        $($( $crate::__no_serde! { $($va)* } )*)*
        $crate::__emit! {
            $w (enum $c
            [$(($v (stringify!($v)) [ $( ( $($tu)* ) )? $( { $($st)* } )? ]))*])
        }
    };
}

/// 要求された trait ごとに生成器を呼ぶ。
#[doc(hidden)]
#[macro_export]
macro_rules! __emit {
    ([$($w:ident)*] $r:tt) => { $( $crate::__emit1! { $w $r } )* };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __emit1 {
    (Serialize (named $c:tt $ser:tt $de:tt $sk:tt)) => { $crate::__ser_named! { $c $ser } };
    (Deserialize (named $c:tt $ser:tt $de:tt $sk:tt)) => { $crate::__de_named! { $c $de $sk } };
    (Serialize (newtype $c:tt $t:tt)) => { $crate::__ser_newtype! { $c } };
    (Deserialize (newtype $c:tt $t:tt)) => { $crate::__de_newtype! { $c $t } };
    (Serialize (tuple $c:tt $ts:tt)) => { $crate::__ser_tuple! { $c $ts } };
    (Deserialize (tuple $c:tt $ts:tt)) => { $crate::__de_tuple! { $c $ts } };
    (Serialize (unit $c:tt)) => { $crate::__ser_unit! { $c } };
    (Deserialize (unit $c:tt)) => { $crate::__de_unit! { $c } };
    (Serialize (enum $c:tt $vs:tt)) => {
        // tuple バリアントの束縛名。`${concat}` に `${index()}` を渡せないので列挙する。
        // 束縛とその使用は同じ構文文脈を共有する必要があるので、ここで一度だけ書く。
        $crate::__ser_enum! { $c $vs [
            __f0 __f1 __f2 __f3 __f4 __f5 __f6 __f7 __f8 __f9 __f10 __f11 __f12 __f13 __f14 __f15
        ] }
    };
    (Deserialize (enum $c:tt $vs:tt)) => { $crate::__de_enum! { $c $vs } };
    ($other:ident $rest:tt) => {
        compile_error!(concat!("expected Serialize or Deserialize, found ", stringify!($other)));
    };
}
