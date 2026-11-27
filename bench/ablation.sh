#!/bin/bash
# Serialize 側の `const { unraw(..) }` を外したときの l_decl のコストを測る。
# raw identifier を諦める代わりに、1フィールドごとの定義が減る。
set -eu
cd "$(dirname "$0")/.."
orig=$(mktemp)
cp src/ser.rs "$orig"
trap 'cp "$orig" src/ser.rs; rm -f "$orig"' EXIT
measure() {
  (cd bench/generated/l_decl
   cargo +nightly check --offline -q
   for i in 1 2 3; do
     sed -i '1i // shift' src/lib.rs
     /usr/bin/time -f "$1 shift_check wall=%e rss=%MkB" cargo +nightly check --offline -q
   done)
}
measure baseline
sed -i 's/const { _p::unraw(\$name) }/$name/g; s/const { _p::unraw(stringify!(\$f)) }/stringify!($f)/g' src/ser.rs
measure no_inline_const
