#!/usr/bin/env python3
"""raw.json を集計する。"""
import json
import statistics as st
from collections import defaultdict
from pathlib import Path

RES = Path(__file__).resolve().parent / "results"
rows = json.loads((RES / "raw.json").read_text())
cells = defaultdict(list)
order = []
for r in rows:
    k = (r["group"], r["scenario"])
    if k not in order:
        order.append(k)
    cells[(*k, "proc" if "proc" in r["crate"] else "decl")].append(r)

print("| group | scenario | n | proc wall | decl wall | decl/proc | proc CPU | decl CPU | decl/proc | proc RSS | decl RSS |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
out = []
for g, s in order:
    p, d = cells[(g, s, "proc")], cells[(g, s, "decl")]
    med = lambda rs, k: st.median(x[k] for x in rs)
    rng = lambda rs: f"{min(x['wall'] for x in rs):.2f}-{max(x['wall'] for x in rs):.2f}"
    pw, dw, pc, dc = med(p, "wall"), med(d, "wall"), med(p, "cpu"), med(d, "cpu")
    print(f"| {g} | {s} | {len(p)} | {pw:.2f} ({rng(p)}) | {dw:.2f} ({rng(d)}) | {dw/pw:.2f} "
          f"| {pc:.2f} | {dc:.2f} | {dc/pc:.2f} | {med(p,'rss_mb'):.0f} | {med(d,'rss_mb'):.0f} |")
    out.append({"group": g, "scenario": s, "n": len(p), "proc_wall": pw, "decl_wall": dw,
                "proc_wall_min": min(x["wall"] for x in p), "proc_wall_max": max(x["wall"] for x in p),
                "decl_wall_min": min(x["wall"] for x in d), "decl_wall_max": max(x["wall"] for x in d),
                "proc_cpu": pc, "decl_cpu": dc,
                "proc_rss": med(p, "rss_mb"), "decl_rss": med(d, "rss_mb")})
(RES / "summary.json").write_text(json.dumps(out, indent=1))
