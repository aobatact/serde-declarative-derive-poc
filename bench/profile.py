#!/usr/bin/env python3
"""差の内訳を取る: rustc のフェーズ別時間。"""
import json
import os
import re
import statistics as st
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "bench" / "generated"
RES = ROOT / "bench" / "results"
PASSES = ["total", "expand_crate", "resolve_crate", "type_check_crate", "MIR_borrow_checking"]
out = {"passes": {}}

for c in ["s_proc", "s_decl", "m_proc", "m_decl", "l_proc", "l_decl",
          "l_proc_attr", "l_decl_attr", "wide_proc", "wide_decl"]:
    d = GEN / c
    subprocess.run(["cargo", "+nightly", "check", "--offline", "-q"], cwd=d, check=True)
    samples = []
    for _ in range(3):
        (d / "src" / "lib.rs").touch()
        r = subprocess.run(["cargo", "+nightly", "rustc", "--offline", "--lib", "--",
                            "-Ztime-passes", "--emit=metadata"],
                           cwd=d, capture_output=True, text=True, env={
                               **os.environ, "CARGO_INCREMENTAL": "0"})
        r.check_returncode()
        t = {}
        for m in re.finditer(r"time:\s+([\d.]+);.*\t(\S+)$", r.stderr, re.M):
            t.setdefault(m[2], float(m[1]))
        t["total"] = max(float(m) for m in re.findall(r"time:\s+([\d.]+);.*\ttotal$", r.stderr, re.M))
        samples.append(t)
    out["passes"][c] = {p: st.median(s.get(p, 0) for s in samples) for p in PASSES}
    print(c, out["passes"][c], flush=True)

(RES / "profile.json").write_text(json.dumps(out, indent=1))
