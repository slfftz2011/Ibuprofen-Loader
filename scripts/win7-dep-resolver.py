#!/usr/bin/env python3
"""
win7-dep-resolver.py —— Win7 兼容依赖链解析器

目标：让 ibuprofen-loader 的 Cargo.lock 里所有依赖都满足
  - edition <= 2021（cargo 1.77.2 才能解析 manifest）
  - rust-version <= 1.77.2 或未声明（Rust 1.77.2 才能编译）

流程：
  1. 用指定工具链跑 `cargo metadata`（默认当前 cargo）得到完整依赖图
  2. 找出所有「坏」依赖（edition==2024 或 MSRV>1.77.2）
  3. 逐一向 crates.io API 查询，找出「最新可用兼容版本」
     （edition<=2021 且 rust-version<=1.77.2，按 semver 取最新）
  4. 输出报告 + 一组 `cargo update -p name@旧版本 --precise 新版本` 命令

用法：
  python3 scripts/win7-dep-resolver.py                 # 使用默认 cargo 解析
  python3 scripts/win7-dep-resolver.py --cargo 1.99.1  # 指定工具链
  python3 scripts/win7-dep-resolver.py --platform x86_64-pc-windows-msvc  # 指定目标平台
  python3 scripts/win7-dep-resolver.py --json /path/to/metadata.json  # 复用已导出 JSON
  python3 scripts/win7-dep-resolver.py --apply         # 自动执行 pin 命令（危险，需确认）

说明：MSRV 阈值默认 1.77.2（Rust 1.77.2 是最后一个内置 Win7 支持的版本）。
      默认用 `--filter-platform x86_64-pc-windows-msvc` 只解析 Windows x64 平台依赖图，
      因为 wasm32-wasi-p2 等专属依赖（wasip2/wit-bindgen/r-efi）不参与 Windows 构建，
      全平台解析会把它们误判为坏依赖（wit-bindgen 0.57 是 edition2024，但根本不会被编译）。
      crates.io 查询结果缓存在 /tmp/cratesio_cache/ 下，可离线重跑。
"""

import argparse
import json
import os
import re
import subprocess
import sys
import urllib.request

MSRV_LIMIT = (1, 77, 2)
CACHE_DIR = "/tmp/cratesio_cache"
UA = "win7-dep-resolver/1.0 (ibuprofen-loader)"

# 已知「声明 MSRV 有误」的 crate：作者在 Cargo.toml 里声明的 rust-version 合规，
# 但实际代码用了更新 Rust 才稳定的 API（这类问题 `cargo metadata` 无法发现，
# 只有真正编译到才会报 E0658）。这里给出它们真正兼容 Rust 1.77.2 的最高版本，
# 解析器会额外把「当前版本 > 该阈值」的视为坏依赖并给出降级建议。
KNOWN_BAD_DECLARATIONS = {
    # 5.3.0+ 在 windows.rs 使用 std::path::absolute（Rust 1.79 才稳定）
    "open": "5.2.0",
}

# ----------------------------------------------------------------------------
# 版本工具
# ----------------------------------------------------------------------------

def _split(v: str):
    """把 '1.2.3+spec-1.1.0' / '0.3.4-rc.1' 之类拆成 (主, 次, 补丁, 是否pre)。"""
    v = (v or "").strip()
    v = v.split("+")[0]  # 去 build 元数据
    m = re.match(r"(\d+)\.(\d+)(?:\.(\d+))?", v)
    if not m:
        return (0, 0, 0, False)
    major = int(m.group(1))
    minor = int(m.group(2))
    patch = int(m.group(3) or 0)
    pre = "-" in v
    return (major, minor, patch, pre)


def semver_key(v: str):
    """可排序的版本 key：release 排在 pre-release 之前。"""
    a, b, c, pre = _split(v)
    return (a, b, c, 0 if not pre else 1)


def msrv_le(v, limit=MSRV_LIMIT):
    """rust-version 字符串是否 <= limit。None 视为兼容。"""
    if not v:
        return True
    a, b, c, _ = _split(v)
    return (a, b, c) <= limit


def edition_ok(e):
    """edition 是否 cargo 1.77.2 可解析。"""
    if not e:
        return True  # 缺省即 2015
    return e in ("2015", "2018", "2021")


def within_known_bad(name: str, num: str):
    """该版本是否 <= 「声明有误」crate 的真实安全版本。"""
    cap = KNOWN_BAD_DECLARATIONS.get(name)
    if cap is None:
        return True
    return _split(num)[:3] <= _split(cap)[:3]


def actually_compatible(name: str, num: str, edition, rust_version):
    """综合 edition / MSRV / 已知声明有误 判断一个版本是否真正兼容 Rust 1.77.2。"""
    return (
        edition_ok(edition)
        and msrv_le(rust_version)
        and within_known_bad(name, num)
    )


# ----------------------------------------------------------------------------
# crates.io 查询（带缓存）
# ----------------------------------------------------------------------------

def fetch_crate(name: str):
    os.makedirs(CACHE_DIR, exist_ok=True)
    cache = os.path.join(CACHE_DIR, f"{name}.json")
    if os.path.exists(cache):
        try:
            with open(cache, encoding="utf-8") as f:
                return json.load(f)
        except (json.JSONDecodeError, OSError):
            pass
    url = f"https://crates.io/api/v1/crates/{name}"
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            data = json.load(r)
    except Exception as e:  # noqa: BLE001
        print(f"  ! 查询 {name} 失败: {e}", file=sys.stderr)
        return None
    with open(cache, "w", encoding="utf-8") as f:
        json.dump(data, f)
    return data


def compatible_versions(name: str):
    """返回 (兼容版本号列表[降序], 全部版本号列表[降序])。"""
    data = fetch_crate(name)
    if not data:
        return [], []
    vers = data.get("versions", [])
    comp = []
    allv = []
    for v in vers:
        num = v.get("num")
        allv.append(num)
        if v.get("yanked"):
            continue
        if actually_compatible(name, num, v.get("edition"), v.get("rust_version")):
            comp.append(num)
    comp.sort(key=semver_key, reverse=True)
    allv.sort(key=semver_key, reverse=True)
    return comp, allv


# ----------------------------------------------------------------------------
# 分析
# ----------------------------------------------------------------------------

def load_metadata(args):
    if args.json:
        with open(args.json, encoding="utf-8") as f:
            return json.load(f)
    cmd = [args.cargo, "metadata", "--format-version", "1"]
    if args.platform:
        cmd += ["--filter-platform", args.platform]
    print(f"$ {' '.join(cmd)}", file=sys.stderr)
    out = subprocess.run(cmd, capture_output=True, text=True, check=False)
    if out.returncode != 0:
        print(out.stderr, file=sys.stderr)
        sys.exit(out.returncode)
    return json.loads(out.stdout)


def find_bad(md):
    bad_edition, bad_msrv, bad_decl = [], [], []
    for p in md["packages"]:
        if not edition_ok(p.get("edition")):
            bad_edition.append(p)
        elif not msrv_le(p.get("rust_version")):
            bad_msrv.append(p)
        elif not within_known_bad(p["name"], p["version"]):
            bad_decl.append(p)
    return bad_edition, bad_msrv, bad_decl


def report(md, args):
    bad_edition, bad_msrv, bad_decl = find_bad(md)
    print(f"依赖总数: {len(md['packages'])}")
    print(f"edition2024 坏依赖: {len(bad_edition)}")
    print(f"MSRV>{'.'.join(map(str, MSRV_LIMIT))} 坏依赖: {len(bad_msrv)}")
    print(f"声明 MSRV 有误（实际用了新 API）坏依赖: {len(bad_decl)}")
    print()

    seen = {}
    for p in bad_edition + bad_msrv + bad_decl:
        seen[p["name"]] = p

    for name, p in sorted(seen.items()):
        cur = p["version"]
        comp, allv = compatible_versions(name)
        # 取当前 major.minor 系列内最新的兼容版本（更可能满足下游 range）
        cur_major = _split(cur)[0]
        same_major = [v for v in comp if _split(v)[0] == cur_major]
        latest_comp = comp[0] if comp else None
        latest_same_major = same_major[0] if same_major else None
        tag = ""
        if not edition_ok(p.get("edition")):
            tag = "edition2024"
        elif not msrv_le(p.get("rust_version")):
            tag = f"MSRV={p.get('rust_version')}"
        elif not within_known_bad(name, cur):
            tag = f"声明MSRV={p.get('rust_version')}但实际用了新API(>={KNOWN_BAD_DECLARATIONS[name]})"
        print(f"### {name}  当前 {cur}  [{tag}]")
        if not comp:
            print("    !! 无兼容版本（全部 >= edition2024 或 MSRV 过高），需换替代 crate 或接受非 Win7")
            continue
        print(f"    最新兼容版本(全系): {latest_comp}")
        if latest_same_major and latest_same_major != latest_comp:
            print(f"    当前主版本号内最新兼容: {latest_same_major}")
        cmd = f"cargo update -p {name}@{cur} --precise {latest_same_major or latest_comp}"
        print(f"    -> {cmd}")
        print()
    return seen


# ----------------------------------------------------------------------------
# main
# ----------------------------------------------------------------------------

def main():
    ap = argparse.ArgumentParser(description="Win7 兼容依赖链解析器")
    ap.add_argument("--cargo", default="cargo", help="cargo 命令（可带工具链，如 +1.99.1）")
    ap.add_argument("--json", default=None, help="直接读已导出的 metadata JSON，跳过 cargo")
    ap.add_argument("--platform", default="x86_64-pc-windows-msvc",
                    help="目标平台（用于 --filter-platform，空串表示全平台）")
    ap.add_argument("--apply", action="store_true", help="自动执行 cargo update 命令")
    args = ap.parse_args()

    md = load_metadata(args)
    seen = report(md, args)

    if args.apply:
        print("== 应用 pin（危险）==", file=sys.stderr)
        for name, p in sorted(seen.items()):
            comp, _ = compatible_versions(name)
            if not comp:
                continue
            same_major = [v for v in comp if _split(v)[0] == _split(p["version"])[0]]
            target = (same_major[0] if same_major else comp[0])
            cmd = ["cargo", "update", "-p", f"{name}@{p['version']}", "--precise", target]
            print("$", " ".join(cmd))
            r = subprocess.run(cmd, check=False)
            if r.returncode != 0:
                print(f"  ! 失败，跳过 {name}", file=sys.stderr)


if __name__ == "__main__":
    main()
