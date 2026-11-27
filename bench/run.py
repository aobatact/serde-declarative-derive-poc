#!/usr/bin/env python3
"""ビルド時間を計測する。proc / decl を交互に実行し、負荷の揺らぎが片方に偏らないようにする。

usage: bench/run.py [--runs N] [--only GROUP,...]
結果は bench/results/raw.json に追記され、bench/report.py で集計する。
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "bench" / "generated"
RES = ROOT / "bench" / "results"

COLD = {
    "cold_check": ["check"],
    "cold_build": ["build"],
    "cold_release": ["build", "--release"],
}
# edit_*  : 同じ長さで定数を書き換える。span がずれないので incremental がよく効く最良ケース。
# shift_* : 先頭に1行足す。以降の span がすべてずれる、普通の編集に近いケース。
EDIT = {
    "edit_check": ["check"],
    "edit_build": ["build"],
    "shift_check": ["check"],
    "shift_build": ["build"],
}
GROUPS = {
    "e": (("e_proc", "e_decl"), ["cold_check", "cold_build"], 9),
    "s": (("s_proc", "s_decl"), ["cold_check", "cold_build", "edit_check", "edit_build", "shift_check", "shift_build"], 7),
    "m": (("m_proc", "m_decl"), ["cold_check", "cold_build", "cold_release", "edit_check", "edit_build", "shift_check", "shift_build"], 7),
    "l": (("l_proc", "l_decl"), ["cold_check", "cold_build", "cold_release", "edit_check", "edit_build", "shift_check", "shift_build"], 5),
    "m_attr": (("m_proc_attr", "m_decl_attr"), ["cold_check", "cold_build", "edit_check", "edit_build", "shift_check", "shift_build"], 5),
    "l_attr": (("l_proc_attr", "l_decl_attr"), ["cold_check", "cold_build", "edit_check", "edit_build", "shift_check", "shift_build"], 5),
    "app": (("app_proc", "app_decl"), ["cold_build", "cold_release", "edit_check", "edit_build", "shift_check", "shift_build"], 5),
    "wide": (("wide_proc", "wide_decl"), ["cold_check", "edit_check", "shift_check"], 5),
}


def cargo(crate, args):
    """子プロセスの壁時計時間、CPU 時間 (user+sys)、最大 RSS を返す。"""
    cmd = ["cargo", "+nightly", *args, "--offline", "-q"]
    start = time.perf_counter()
    p = subprocess.Popen(cmd, cwd=GEN / crate, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    stderr = p.stderr.read()
    _, status, ru = os.wait4(p.pid, 0)
    wall = time.perf_counter() - start
    if status != 0:
        raise RuntimeError(f"{crate} {args}: {stderr.decode()[-2000:]}")
    return {"wall": wall, "cpu": ru.ru_utime + ru.ru_stime, "rss_mb": ru.ru_maxrss / 1024}


def clean(crate):
    shutil.rmtree(GEN / crate / "target", ignore_errors=True)


def edit(crate, scenario):
    f = GEN / crate / "src" / "lib.rs"
    s = f.read_text()
    if scenario.startswith("shift"):
        f.write_text("// shift\n" + s)
    else:
        f.write_text(re.sub(r"pub const REV: u32 = (\d+);",
                            lambda m: f"pub const REV: u32 = {int(m[1]) + 1:06};", s, count=1))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int)
    ap.add_argument("--only")
    ap.add_argument("--scenarios", help="計測するシナリオを絞る。既存の同名データは置き換える")
    a = ap.parse_args()
    RES.mkdir(exist_ok=True)
    out = RES / "raw.json"
    rows = json.loads(out.read_text()) if out.exists() else []
    groups = a.only.split(",") if a.only else list(GROUPS)
    wanted = a.scenarios.split(",") if a.scenarios else None
    if wanted:
        rows = [r for r in rows if not (r["group"] in groups and r["scenario"] in wanted)]
    for g in groups:
        pair, scenarios, runs = GROUPS[g]
        runs = a.runs or runs
        for sc in scenarios:
            if wanted and sc not in wanted:
                continue
            if sc in EDIT:
                for c in pair:
                    edit(c, "edit")  # REV を固定長にそろえる
                    cargo(c, EDIT[sc])  # 依存を温めておく
            for r in range(runs):
                order = pair if r % 2 == 0 else pair[::-1]
                for c in order:
                    if sc in COLD:
                        clean(c)
                        m = cargo(c, COLD[sc])
                    else:
                        edit(c, sc)
                        m = cargo(c, EDIT[sc])
                    rows.append({"group": g, "crate": c, "scenario": sc, "run": r, **m})
                    print(f"{g:7} {sc:13} {c:14} wall={m['wall']:7.2f} cpu={m['cpu']:7.2f}", flush=True)
            out.write_text(json.dumps(rows))


if __name__ == "__main__":
    main()
