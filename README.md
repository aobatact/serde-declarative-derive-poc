# serde-declarative-derive-poc

serde の `Serialize` / `Deserialize` の derive を、proc-macro を使わずに `macro_rules!` だけで実装した PoC です。
nightly の次の機能を使っています。

- `macro_derive`（[RFC 3698](https://rust-lang.github.io/rfcs/3698-declarative-derive-macros.html), [#143549](https://github.com/rust-lang/rust/issues/143549)）: `macro_rules!` で derive を定義する
- `macro_attr`（[RFC 3697](https://rust-lang.github.io/rfcs/3697-declarative-attribute-macros.html), [#143547](https://github.com/rust-lang/rust/issues/143547)）: `macro_rules!` で attribute macro を定義する
- `macro_metavar_expr`（[#83527](https://github.com/rust-lang/rust/issues/83527)）: `${index()}` / `${count()}` で再帰なしに展開する

目的は、serde_derive とのビルド時間の比較です。

## 使い方

マクロは利用クレートで展開されるので、利用側にも feature gate が必要です。

```rust
#![feature(macro_derive, macro_metavar_expr)]

use serde_declarative_derive_poc::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: u32,
    pub name: String,
}
```

`#[serde(...)]` を使うときは、`#[derive]` の代わりに `#[serde_item]` を使います。
`macro_rules!` の derive では helper attribute を宣言できないためです（RFC 3698 では future work とされています）。

```rust
#![feature(macro_derive, macro_metavar_expr, macro_attr)]

use serde_declarative_derive_poc::serde_item;

#[serde_item(Serialize, Deserialize)]
#[derive(Debug, Default)]
pub struct User {
    #[serde(rename = "user_id")]
    pub id: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(skip)]
    pub cache: u64,
}
```

`#[derive]` のまま書きたいときは、derive の後ろに `#[serde_strip]` を置きます。

```rust
#![feature(macro_derive, macro_metavar_expr, macro_attr)]

use serde_declarative_derive_poc::{Deserialize, Serialize, serde_strip};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde_strip]
pub struct User {
    #[serde(rename = "user_id")]
    pub id: u32,
    #[serde(default)]
    pub tags: Vec<String>,
}
```

derive は、自分より後ろにある attribute macro より先に展開されます。
そのため derive は `#[serde(...)]` 付きの項目を読めて、そのあと `#[serde_strip]` が元の項目から `#[serde(...)]` を取り除きます。
この展開順は nightly（1.101.0、2026-10-19）で確かめた動作で、仕様で保証されているかは確認していません。

次の書き方はコンパイルエラーにしています。

- `#[serde_strip]` を `#[derive(Serialize, Deserialize)]` より前に置いた（そのままだと属性が黙って無視されるため）
- `#[serde(...)]` があるのに `#[serde_strip]` がない
- `use ... as` で `serde_strip` の名前を変えた（derive が見分けられないため）

## 対応範囲

- struct（名前付き、tuple、newtype、unit）と enum（externally tagged のみ）
- ジェネリクス（ライフタイム、境界、const generics、デフォルト値、`where`）
- `#[serde_item]` と `#[serde_strip]` での属性
  - フィールド: `rename`、`skip`、`default`
  - バリアント: `rename`

生成コードは serde_derive の展開結果に揃えてあります。
出力とエラー文言が serde_derive と一致することを `tests/parity.rs` で確認しています。

### 制約

- nightly が必要で、利用側にも `#![feature(...)]` が要ります
- 未対応の属性: `flatten`、`tag`、`rename_all`、`borrow`、`with`、`skip_serializing_if` など
- `#[serde_item]` と `#[serde_strip]` の属性解析は tt-muncher なので `recursion_limit` に当たります。`#[serde_item]` で測った、既定の上限で扱える数は次のとおりです（`#[serde_strip]` は同じ解析器を使いますが、上限は測っていません）
  - フィールドに属性なし: 444
  - 半分のフィールドに属性: 74
  - 全フィールドに属性: 55
  - バリアント: 112
- tuple バリアントは 16 要素まで
- 型パラメータには無条件で `T: Serialize` / `T: Deserialize<'de>` が付きます

## ビルド時間

壁時計時間の中央値（秒）です。
rustc 1.101.0-nightly (2026-10-19)、serde 1.0.229、WSL2 の 8 コアで計測しました。

| シナリオ | 型の数 | serde_derive | macro_rules! 版 | 比 |
|---|---|---|---|---|
| 依存込みのクリーンビルド | 0 | 5.67 | 2.34 | 0.41 |
| | 10 | 6.01 | 2.77 | 0.46 |
| | 100 | 8.32 | 5.35 | 0.64 |
| | 1000 | 38.07 | 38.81 | 1.02 |
| 先頭に 1 行足した後の再ビルド | 100 | 3.18 | 4.16 | 1.31 |
| | 1000 | 36.52 | 41.26 | 1.13 |

- 速くなるのは、`syn` などの依存をビルドしない分の固定費（約 3.3 秒）です
- 型が増えると型検査と借用検査が支配的になり、差は消えます
- 編集後の再ビルドは `macro_rules!` 版が 1〜3 割遅くなりました。原因は特定できていません

全シナリオの結果は `bench/results/` にあります。

## ベンチの再実行

```sh
python3 bench/gen.py      # bench/generated/ に比較用のクレートを生成
python3 bench/run.py      # 計測（全シナリオで 2 時間近くかかる）
python3 bench/report.py   # 集計
```

`bench/run.py --only m --scenarios cold_build` のように、グループとシナリオを絞れます。

## テスト

```sh
cargo test
```
