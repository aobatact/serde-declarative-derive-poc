#!/usr/bin/env python3
"""ベンチマーク用クレートを生成する。

どの variant も型定義は同一で、違いは derive の手段だけ。
  proc      : serde + serde_derive
  decl      : このクレートの #[derive]
  proc_attr : serde_derive + #[serde(...)]
  decl_attr : このクレートの #[serde_item] + #[serde(...)]
"""
import random
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "bench" / "generated"
PRIMS = ["u32", "u64", "i64", "f64", "bool", "String", "Option<String>", "Option<u32>",
         "Vec<u32>", "Vec<String>", "BTreeMap<String, String>"]
WORDS = "id name kind value count label state owner title body url size tags score".split()


def attrs(variant, rng):
    """属性付き variant では約半数のフィールドに属性を付ける。"""
    if not variant.endswith("_attr"):
        return ""
    r = rng.random()
    if r < 0.25:
        return f'#[serde(rename = "x_{rng.randrange(10**6)}")] '
    if r < 0.45:
        return "#[serde(default)] "
    if r < 0.5:
        return "#[serde(skip)] "
    return ""


def head(variant):
    if variant.endswith("_attr") and variant.startswith("decl"):
        return "#[serde_item(Serialize, Deserialize)]\n#[derive(Debug, Clone, Default)]\n"
    return "#[derive(Debug, Clone, Default, Serialize, Deserialize)]\n"


def head_enum(variant):
    return head(variant).replace(", Default", "")


def field_ty(rng, known):
    if known and rng.random() < 0.15:
        return rng.choice([f"Option<Box<{rng.choice(known)}>>", f"Vec<{rng.choice(known)}>"])
    return rng.choice(PRIMS)


def gen_types(variant, n, seed=1):
    rng = random.Random(seed)  # variant に依らず同じ型を生成する
    arng = random.Random(seed + 1)
    known, out, names = [], [], []
    for i in range(n):
        name = f"T{i}"
        k = i % 5
        if k == 4:
            variants = []
            for j in range(rng.randint(3, 8)):
                a = ""
                if variant.endswith("_attr") and arng.random() < 0.4:
                    a = f'#[serde(rename = "v_{j}")] '
                shape = rng.randrange(4)
                if shape == 0:
                    variants.append(f"    {a}V{j},")
                elif shape == 1:
                    variants.append(f"    {a}V{j}({field_ty(rng, known)}),")
                elif shape == 2:
                    variants.append(f"    {a}V{j}({rng.choice(PRIMS)}, {rng.choice(PRIMS)}),")
                else:
                    fs = ", ".join(f"f{m}: {field_ty(rng, known)}" for m in range(rng.randint(1, 4)))
                    variants.append(f"    {a}V{j} {{ {fs} }},")
            out.append(head_enum(variant) + f"pub enum {name} {{\n" + "\n".join(variants) + "\n}\n")
        elif k == 3:
            out.append(head(variant) + f"pub struct {name}(pub {field_ty(rng, known)});\n")
            known.append(name)
        else:
            fields = []
            for j in range(rng.randint(4, 10)):
                fname = f"{rng.choice(WORDS)}_{j}"
                fields.append(f"    {attrs(variant, arng)}pub {fname}: {field_ty(rng, known)},")
            out.append(head(variant) + f"pub struct {name} {{\n" + "\n".join(fields) + "\n}\n")
            known.append(name)
        names.append(name)
    return "\n".join(out), names


def gen_wide(variant, n):
    """1つの struct / enum に n 個のフィールド・バリアントを持たせる。"""
    fields = "\n".join(f"    pub field_{i}: u32," for i in range(n))
    variants = "\n".join(f"    V{i}(u32)," for i in range(n))
    return (head(variant) + f"pub struct Wide {{\n{fields}\n}}\n\n"
            + head_enum(variant) + f"pub enum WideEnum {{\n{variants}\n}}\n"), ["Wide"]


def write(name, variant, body, type_names, app):
    d = OUT / name
    (d / "src").mkdir(parents=True, exist_ok=True)
    if variant.startswith("proc"):
        dep = 'serde = { version = "1", features = ["derive"] }\n'
        prelude = "use serde::{Deserialize, Serialize};\n"
        features = ""
    else:
        dep = f'serde-declarative-derive-poc = {{ path = "{ROOT}" }}\n'
        features = "macro_derive, macro_metavar_expr"
        imports = "Deserialize, Serialize"
        if variant.endswith("_attr"):
            features += ", macro_attr"
            imports += ", serde_item"
        prelude = f"use serde_declarative_derive_poc::{{{imports}}};\n"
        features = f"#![feature({features})]\n"
    if app:
        dep += 'serde_json = "1"\n'
    (d / "Cargo.toml").write_text(
        f'[package]\nname = "{name.replace("_", "-")}"\nversion = "0.1.0"\nedition = "2024"\n\n'
        f"[dependencies]\n{dep}\n[workspace]\n")
    src = (features + "#![allow(unused_imports, dead_code, non_camel_case_types)]\n" + prelude
           + "use std::collections::BTreeMap;\n\npub const REV: u32 = 0;\n\n" + body)
    if app:
        # generic のままだと rlib ではコード生成されないので単相化する
        calls = "\n".join(
            f"    if let Ok(v) = serde_json::from_str::<{t}>(s) "
            f"{{ n += serde_json::to_string(&v).unwrap().len(); }}" for t in type_names)
        src += f"\npub fn run(s: &str) -> usize {{\n    let mut n = 0;\n{calls}\n    n\n}}\n"
    (d / "src" / "lib.rs").write_text(src)
    (d / "src" / "extra.rs").write_text("")


def main():
    sizes = {"e": 0, "s": 10, "m": 100, "l": 1000}
    for label, n in sizes.items():
        for v in ["proc", "decl", "proc_attr", "decl_attr"]:
            body, names = gen_types(v, n)
            write(f"{label}_{v}", v, body, names, False)
    for v in ["proc", "decl"]:
        body, names = gen_types(v, 100)
        write(f"app_{v}", v, body, [t for i, t in enumerate(names) if i % 5 != 4], True)
        body, names = gen_wide(v, 500)
        write(f"wide_{v}", v, body, names, False)


if __name__ == "__main__":
    sys.exit(main())
