//! `#[serde_item(...)]` の実装。
//!
//! 属性の取捨はフィールドごとに判断が要るので、ここだけは tt-muncher になる。
//! 再帰の深さはフィールド数と属性数に比例し、既定の `recursion_limit` (128) に制約される。
//! 属性のないフィールドは4個ずつ処理する。
//!
//! 対応する属性:
//! * 名前付きフィールド: `rename = "..."`, `skip`, `default`
//! * バリアント: `rename = "..."`
//!
//! tuple のフィールド、バリアント内のフィールド、コンテナの `#[serde(...)]` は未対応。

#[doc(hidden)]
#[macro_export]
macro_rules! __attr {
    ($w:tt $(#[$($a:tt)*])* $v:vis struct $($r:tt)*) => {
        $crate::__attr! { @head ($w [$(#[$($a)*])* $v] struct) [] $($r)* }
    };
    ($w:tt $(#[$($a:tt)*])* $v:vis enum $($r:tt)*) => {
        $crate::__attr! { @head ($w [$(#[$($a)*])* $v] enum) [] $($r)* }
    };
    // 本体の手前まで読み飛ばす
    (@head ($w:tt [$($p:tt)*] struct) [$($h:tt)*] { $($b:tt)* }) => {
        $crate::__attr! { @fa ($w [$($p)*] struct [$($h)*]) [] [] [] [] [] () [] [] $($b)* , }
    };
    (@head ($w:tt [$($p:tt)*] enum) [$($h:tt)*] { $($b:tt)* }) => {
        $crate::__attr! { @va ($w [$($p)*] enum [$($h)*]) [] [] [] () $($b)* , }
    };
    (@head ($w:tt [$($p:tt)*] $k:ident) [$($h:tt)*] ;) => {
        $($p)* $k $($h)* ;
        $crate::__item! { $w [] $($p)* $k $($h)* ; }
    };
    (@head $x:tt [$($h:tt)*] $t:tt $($r:tt)*) => {
        $crate::__attr! { @head $x [$($h)* $t] $($r)* }
    };

    // --- 名前付きフィールド ---
    // 引数は 文脈 / 再出力するフィールド / ser / de / skip / 残す属性 / rename / default / skip
    // 本体の末尾には `,` を足してあるので、元の末尾カンマと合わせて `,` が余ることがある
    (@fa ($w:tt [$($p:tt)*] $k:ident [$($h:tt)*]) [$($st:tt)*] $ser:tt $de:tt $sk:tt [] () [] [] $(,)?) => {
        $($p)* $k $($h)* { $($st)* }
        $crate::__item! { $w [$ser $de $sk] $($p)* $k $($h)* {} }
    };
    // 属性のないフィールドは4個ずつ処理して再帰を浅くする
    (@fa $x:tt [$($st:tt)*] [$($ser:tt)*] [$($de:tt)*] $sk:tt [] () [] []
        $v0:vis $f0:ident : $t0:ty , $v1:vis $f1:ident : $t1:ty ,
        $v2:vis $f2:ident : $t2:ty , $v3:vis $f3:ident : $t3:ty , $($r:tt)*) => {
        $crate::__attr! { @fa $x
            [$($st)* $v0 $f0: $t0, $v1 $f1: $t1, $v2 $f2: $t2, $v3 $f3: $t3,]
            [$($ser)*
                ($f0 (stringify!($f0)) $t0 [] [x]) ($f1 (stringify!($f1)) $t1 [] [x])
                ($f2 (stringify!($f2)) $t2 [] [x]) ($f3 (stringify!($f3)) $t3 [] [x])]
            [$($de)*
                ($f0 (stringify!($f0)) $t0 [] [x]) ($f1 (stringify!($f1)) $t1 [] [x])
                ($f2 (stringify!($f2)) $t2 [] [x]) ($f3 (stringify!($f3)) $t3 [] [x])]
            $sk [] () [] [] $($r)* }
    };
    // `#[serde(a, b)]` は `#[serde(a)] #[serde(b)]` に分解する
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt $keep:tt $nm:tt $d:tt $s:tt
        #[serde($k:ident $(= $val:literal)?, $($more:tt)+)] $($r:tt)*) => {
        $crate::__attr! { @fa $x $st $ser $de $sk $keep $nm $d $s
            #[serde($k $(= $val)?)] #[serde($($more)+)] $($r)* }
    };
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt $keep:tt $nm:tt $d:tt $s:tt
        #[serde(rename = $name:literal $(,)?)] $($r:tt)*) => {
        $crate::__attr! { @fa $x $st $ser $de $sk $keep ($name) $d $s $($r)* }
    };
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt $keep:tt $nm:tt $d:tt $s:tt
        #[serde(default $(,)?)] $($r:tt)*) => {
        $crate::__attr! { @fa $x $st $ser $de $sk $keep $nm [x] $s $($r)* }
    };
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt $keep:tt $nm:tt $d:tt $s:tt
        #[serde(skip $(,)?)] $($r:tt)*) => {
        $crate::__attr! { @fa $x $st $ser $de $sk $keep $nm $d [x] $($r)* }
    };
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt $keep:tt $nm:tt $d:tt $s:tt
        #[serde($($other:tt)*)] $($r:tt)*) => {
        compile_error!(concat!(
            "unsupported field attribute: #[serde(", stringify!($($other)*), ")]"
        ));
    };
    (@fa $x:tt $st:tt $ser:tt $de:tt $sk:tt [$($keep:tt)*] $nm:tt $d:tt $s:tt
        #[$($other:tt)*] $($r:tt)*) => {
        $crate::__attr! { @fa $x $st $ser $de $sk [$($keep)* #[$($other)*]] $nm $d $s $($r)* }
    };
    // フィールド本体に到達したら結果を畳み込む
    (@fa $x:tt [$($st:tt)*] $ser:tt $de:tt [$($sk:tt)*] [$($keep:tt)*] $nm:tt $d:tt [x]
        $fv:vis $f:ident : $t:ty , $($r:tt)*) => {
        $crate::__attr! { @fa $x [$($st)* $($keep)* $fv $f: $t,] $ser $de [$($sk)* $f]
            [] () [] [] $($r)* }
    };
    (@fa $x:tt [$($st:tt)*] [$($ser:tt)*] [$($de:tt)*] $sk:tt [$($keep:tt)*] $nm:tt [] []
        $fv:vis $f:ident : $t:ty , $($r:tt)*) => {
        $crate::__attr! { @fa $x [$($st)* $($keep)* $fv $f: $t,]
            [$($ser)* ($f ($crate::__nm!($nm $f)) $t [] [x])]
            [$($de)* ($f ($crate::__nm!($nm $f)) $t [] [x])]
            $sk [] () [] [] $($r)* }
    };
    (@fa $x:tt [$($st:tt)*] [$($ser:tt)*] [$($de:tt)*] $sk:tt [$($keep:tt)*] $nm:tt [x] []
        $fv:vis $f:ident : $t:ty , $($r:tt)*) => {
        $crate::__attr! { @fa $x [$($st)* $($keep)* $fv $f: $t,]
            [$($ser)* ($f ($crate::__nm!($nm $f)) $t [x] [])]
            [$($de)* ($f ($crate::__nm!($nm $f)) $t [x] [])]
            $sk [] () [] [] $($r)* }
    };

    // --- バリアント ---
    (@va ($w:tt [$($p:tt)*] $k:ident [$($h:tt)*]) [$($st:tt)*] $nv:tt [] () $(,)?) => {
        $($p)* $k $($h)* { $($st)* }
        $crate::__item! { $w [$nv] $($p)* $k $($h)* {} }
    };
    (@va $x:tt $st:tt $nv:tt $keep:tt $nm:tt #[serde(rename = $name:literal $(,)?)] $($r:tt)*) => {
        $crate::__attr! { @va $x $st $nv $keep ($name) $($r)* }
    };
    (@va $x:tt $st:tt $nv:tt $keep:tt $nm:tt #[serde($($other:tt)*)] $($r:tt)*) => {
        compile_error!(concat!(
            "unsupported variant attribute: #[serde(", stringify!($($other)*), ")]"
        ));
    };
    (@va $x:tt $st:tt $nv:tt [$($keep:tt)*] $nm:tt #[$($other:tt)*] $($r:tt)*) => {
        $crate::__attr! { @va $x $st $nv [$($keep)* #[$($other)*]] $nm $($r)* }
    };
    (@va $x:tt [$($st:tt)*] [$($nv:tt)*] [$($keep:tt)*] $nm:tt $v:ident
        $( ( $($tu:tt)* ) )? $( { $($sf:tt)* } )? $(= $d:expr)? , $($r:tt)*) => {
        $crate::__attr! { @va $x
            [$($st)* $($keep)* $v $( ( $($tu)* ) )? $( { $($sf)* } )? $(= $d)? ,]
            [$($nv)* ($v ($crate::__nm!($nm $v)) [ $( ( $($tu)* ) )? $( { $($sf)* } )? ])]
            [] () $($r)* }
    };
}

/// rename が無ければ識別子から名前を作る。再帰の深さに数えられないよう独立させている。
#[doc(hidden)]
#[macro_export]
macro_rules! __nm {
    (() $i:ident) => { stringify!($i) };
    (($name:literal) $i:ident) => { $name };
}
