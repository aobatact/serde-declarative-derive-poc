//! `#[serde(...)]` の解析。`#[serde_item]` と `#[serde_strip]` で共有する。
//!
//! 先頭のモードで出力を切り替える:
//! * `emit`   : `#[serde_item]`。属性を取り除いた項目と impl を出す
//! * `strip`  : `#[serde_strip]`。属性を取り除いた項目だけを出す
//! * `derive` : `#[serde_strip]` 付きの `#[derive]`。impl だけを出す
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
    ($m:ident $w:tt $(#[$($a:tt)*])* $v:vis struct $($r:tt)*) => {
        $crate::__attr! { @head ($m $w [$(#[$($a)*])* $v] struct) [] $($r)* }
    };
    ($m:ident $w:tt $(#[$($a:tt)*])* $v:vis enum $($r:tt)*) => {
        $crate::__attr! { @head ($m $w [$(#[$($a)*])* $v] enum) [] $($r)* }
    };
    // 本体の手前まで読み飛ばす
    (@head ($m:ident $w:tt [$($p:tt)*] struct) [$($h:tt)*] { $($b:tt)* }) => {
        $crate::__attr! { @fa ($m $w [$($p)*] struct [$($h)*]) [] [] [] [] [] () [] [] $($b)* , }
    };
    (@head ($m:ident $w:tt [$($p:tt)*] enum) [$($h:tt)*] { $($b:tt)* }) => {
        $crate::__attr! { @va ($m $w [$($p)*] enum [$($h)*]) [] [] [] () $($b)* , }
    };
    (@head ($m:ident $w:tt [$($p:tt)*] $k:ident) [$($h:tt)*] ;) => {
        $crate::__attr_out! { $m $w [] [$($p)* $k $($h)*] [;] [;] }
    };
    (@head $x:tt [$($h:tt)*] $t:tt $($r:tt)*) => {
        $crate::__attr! { @head $x [$($h)* $t] $($r)* }
    };

    // --- 名前付きフィールド ---
    // 引数は 文脈 / 再出力するフィールド / ser / de / skip / 残す属性 / rename / default / skip
    // 本体の末尾には `,` を足してあるので、元の末尾カンマと合わせて `,` が余ることがある
    (@fa ($m:ident $w:tt [$($p:tt)*] $k:ident [$($h:tt)*]) [$($st:tt)*] $ser:tt $de:tt $sk:tt [] () [] [] $(,)?) => {
        $crate::__attr_out! { $m $w [$ser $de $sk] [$($p)* $k $($h)*] [{ $($st)* }] [{}] }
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
    (@va ($m:ident $w:tt [$($p:tt)*] $k:ident [$($h:tt)*]) [$($st:tt)*] $nv:tt [] () $(,)?) => {
        $crate::__attr_out! { $m $w [$nv] [$($p)* $k $($h)*] [{ $($st)* }] [{}] }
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

/// モードごとの出力。`$item` は本体を除いた項目の頭、`$body` は属性を取り除いた本体。
/// 正規形はできているので、`__item!` には中身のない本体を渡す。
#[doc(hidden)]
#[macro_export]
macro_rules! __attr_out {
    (emit $w:tt $l:tt [$($item:tt)*] [$($body:tt)*] [$($empty:tt)*]) => {
        $($item)* $($body)*
        $crate::__item! { $w $l $($item)* $($empty)* }
    };
    (strip $w:tt $l:tt [$($item:tt)*] [$($body:tt)*] [$($empty:tt)*]) => {
        $($item)* $($body)*
    };
    (derive $w:tt $l:tt [$($item:tt)*] [$($body:tt)*] [$($empty:tt)*]) => {
        $crate::__item! { $w $l $($item)* $($empty)* }
    };
}

/// derive の入口。外側の属性に `#[serde_strip]` があれば属性付きの経路に回す。
///
/// 見分けられるのは `serde_strip`、`a::serde_strip`、`::a::serde_strip` の形だけ。
/// `use ... as` で名前を変えると見落とすので、そのときは `__no_serde!` がエラーにする。
#[doc(hidden)]
#[macro_export]
macro_rules! __derive {
    ($w:tt [$($a:tt)*] #[serde_strip] $($r:tt)*) => {
        $crate::__attr! { derive $w $($a)* $($r)* }
    };
    ($w:tt [$($a:tt)*] #[$(::)? $p:ident :: serde_strip] $($r:tt)*) => {
        $crate::__attr! { derive $w $($a)* $($r)* }
    };
    ($w:tt [$($a:tt)*] #[$($x:tt)*] $($r:tt)*) => {
        $crate::__derive! { $w [$($a)* #[$($x)*]] $($r)* }
    };
    ($w:tt [$($a:tt)*] $($r:tt)*) => {
        $crate::__item! { $w [] $($a)* $($r)* }
    };
}

/// `#[serde_strip]` なしの derive が `#[serde(...)]` を見つけたらエラーにする。
/// 項目の位置に1つずつ並べて展開するので、再帰の深さには数えられない。
#[doc(hidden)]
#[macro_export]
macro_rules! __no_serde {
    (serde $($x:tt)*) => {
        compile_error!(concat!(
            "#[serde(...)] needs #[serde_strip] placed after #[derive(Serialize, Deserialize)]. ",
            "It must be named `serde_strip`: renaming it with `use ... as` is not supported"
        ));
    };
    ($($x:tt)*) => {};
}

/// `#[serde_strip]` より後ろに Serialize / Deserialize の derive があればエラーにする。
/// その順序だと derive に届く前に属性が消え、黙って無視されてしまう。
#[doc(hidden)]
#[macro_export]
macro_rules! __strip_order {
    (derive ($($d:tt)*)) => { $crate::__strip_order! { @list $($d)* } };
    (@list Serialize $($r:tt)*) => { $crate::__strip_order! { @err } };
    (@list Deserialize $($r:tt)*) => { $crate::__strip_order! { @err } };
    (@list $t:tt $($r:tt)*) => { $crate::__strip_order! { @list $($r)* } };
    (@list) => {};
    (@err) => {
        compile_error!("#[serde_strip] must be placed after #[derive(Serialize, Deserialize)]");
    };
    ($($x:tt)*) => {};
}
