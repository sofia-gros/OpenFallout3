#!/usr/bin/env python3
"""スロット別 FFI＋振り分け表の機械生成器。

入力（保持マニフェスト系）:
  - gen9 census_refined.jsonl … 保持母集団 14,613 関数の実効階層
  - gen9 標本ラップ manifest.json … 配置済み保持ユニット（120 件）と
    その外部ターゲット一覧
  - gen8 全数実行 residue.tsv / results.jsonl（VM＋PC スナップショット）
    … 生成で届いた行（stage=ok）と残り母集団
  - 台帳 chunks/ledger-*.tsv … 判定「合格」の VA 集合
  - work/ext_targets.jsonl … 本レーンの抽出による外部ターゲット一覧
  - f3_decomp/build/units.json … VA -> マングル名・所属ユニット

出力:
  - crate/ … 単体クレート fo3-wiring-ffi（振り分け表＋FFI 型）
  - out/generation_report.json … 全数集計
  - out/ffi_failures.jsonl … FFI 化できなかった VA と理由

振り分け規則（優先順）:
  1. gen8 が生成済み -> GENERATED
  2. 台帳で合格 -> RUST_LEDGER
  3. gen9 census で実効階層 1..3 -> RETAINED（階層を保持）
  4. それ以外 -> COMPAT（互換イメージの原典コード）
"""
import json, os, re, sys, collections

BASE = "/home/hatch/workspace/openfallout3"
W = BASE + "/machine-verify/wiring-ffi"
sys.path.insert(0, W)
sys.path.insert(0, BASE + "/machine-verify/gen8")
import sigdecode
import demangle as demangle_mod

KIND_GENERATED = 0
KIND_RUST_LEDGER = 1
KIND_RETAINED = 2
KIND_COMPAT = 3
KIND_NAME = {0: "GENERATED", 1: "RUST_LEDGER", 2: "RETAINED", 3: "COMPAT"}


def load_inputs():
    data = {}
    # units.json: VA -> (symbol, unit, size)
    u = json.load(open(BASE + "/f3_decomp/build/units.json"))
    sym_of = {}
    for un in u["units"]:
        for f in un["functions"]:
            va = int(f["address"], 16)
            if va not in sym_of:
                sym_of[va] = (f["symbol"], un["source"], f["size"])
    data["sym_of"] = sym_of

    # function_index.json: 関数開始点の全集合（シンボルなしを含む）
    fi = json.load(open(BASE + "/f3_decomp/build/function_index.json"))
    data["findex"] = set(int(e["address"], 16) for e in fi)

    # gen8 生成済み集合
    generated = set()
    for path in (BASE + "/machine-verify/gen8/out/full/results.jsonl",
                 W + "/inputs/results_pc.jsonl"):
        try:
            for line in open(path):
                r = json.loads(line)
                if r.get("stage") == "ok" and r.get("va"):
                    generated.add(int(r["va"], 16))
        except FileNotFoundError:
            pass
    data["generated"] = generated

    # gen8 母集団（residue の VA 行）
    gen8_pop = set()
    n_nova = 0
    for path in (BASE + "/machine-verify/gen8/out/full/residue.tsv",
                 W + "/inputs/residue_pc.tsv"):
        try:
            with open(path) as fh:
                fh.readline()
                for line in fh:
                    va = line.split("\t", 1)[0]
                    if va and va != "-":
                        gen8_pop.add(int(va, 16))
                    elif va == "-":
                        n_nova += 1
        except FileNotFoundError:
            pass
    data["gen8_pop"] = gen8_pop
    data["gen8_nova_rows"] = n_nova

    # gen9 census: VA -> eff_tier
    census = {}
    for line in open(BASE + "/machine-verify/gen9/work/census_refined.jsonl"):
        r = json.loads(line)
        census[r["va"]] = r["eff_tier"]
    data["census"] = census

    # 台帳の合格集合
    ledger_pass = set()
    ledger_all = set()
    import glob
    for path in glob.glob(BASE + "/audit/chunks/ledger-*.tsv"):
        with open(path, errors="replace") as fh:
            header = fh.readline()
            for line in fh:
                parts = line.rstrip("\n").split("\t")
                if len(parts) < 5:
                    continue
                vas = parts[0].strip()
                try:
                    va = int(vas, 16)
                except ValueError:
                    continue
                ledger_all.add(va)
                if parts[4].strip() == "合格":
                    ledger_pass.add(va)
    data["ledger_pass"] = ledger_pass
    data["ledger_all"] = ledger_all

    # gen9 標本ラップ: 配置済み保持ユニットと外部ターゲット
    man = json.load(open(BASE + "/machine-verify/gen9/work/wrapped/manifest.json"))
    wrapped = {}
    ext_pairs = []
    for un in man["units"]:
        wrapped[un["va"]] = un["slot"]
        for t in un["deps"]["ext_targets"]:
            ext_pairs.append((un["va"], t))
    data["wrapped"] = wrapped

    # 本レーン抽出の外部ターゲット
    ext_targets = set()
    try:
        for line in open(W + "/work/ext_targets.jsonl"):
            r = json.loads(line)
            ext_pairs.append((r["va"], None))
            for t in r["targets"]:
                ext_targets.add(t)
                ext_pairs.append((r["va"], t))
    except FileNotFoundError:
        pass
    data["ext_targets"] = ext_targets
    data["ext_pairs"] = ext_pairs

    # 背骨スロット VA（接ぎ木ツリーの dispatch.rs から）
    spine = set()
    disp = open(BASE + "/machine-verify/wiring/graft-tree/crates/"
                "fo3_spine/src/dispatch.rs").read()
    for m in re.finditer(r"slot_([0-9a-f]{8})", disp):
        spine.add(int(m.group(1), 16))
    data["spine"] = spine
    return data


def route(data):
    """母集団の和集合を作り、各 VA の振り分けを決める。"""
    pop = set()
    pop |= data["gen8_pop"]
    pop |= set(data["census"].keys())
    pop |= data["ext_targets"]
    pop |= set(data["wrapped"].keys())
    pop |= data["spine"]
    entries = {}
    for va in pop:
        if va in data["generated"]:
            entries[va] = (KIND_GENERATED, 0)
        elif va in data["ledger_pass"]:
            entries[va] = (KIND_RUST_LEDGER, 0)
        elif va in data["census"]:
            entries[va] = (KIND_RETAINED, data["census"][va])
        else:
            entries[va] = (KIND_COMPAT, 0)
    return entries


BAD_IDENT = ("FUN_", "DAT_", "Cls_")


def display_name(sym):
    """コメント用の表示名（逆コンパイル由来の識別子を含む場合は None）。"""
    info = demangle_mod.demangle_lite(sym)
    if info is None or info.get("name") is None:
        return None
    name = info["name"]
    scopes = info.get("scopes") or []
    if info["kind"] in ("ctor", "dtor"):
        # 特殊名では scopes の先頭だけがクラス名（残りは符号化チャンクの
        # 誤読のことがある）
        text = scopes[0] if scopes else name
    else:
        text = "::".join(list(reversed(scopes)) + [name])
    if any(b in text for b in BAD_IDENT):
        return None
    return text


def ffi_signature(va, sym):
    """FFI 型文字列を作る。(text, None) か (None, 失敗カテゴリ)。"""
    try:
        d = sigdecode.decode_function(sym)
    except sigdecode.DecodeFail as e:
        return None, "decode_fail:" + str(e)
    if d["rust_abi"] is None:
        return None, "unsupported_convention:" + str(d["conv_name"])
    if d["varargs"] and d["conv_name"] != "cdecl":
        return None, "varargs_non_cdecl"
    params = []
    is_instance = (d["kind"] in ("method", "ctor", "dtor")
                   and not d["is_static"]) or \
        (d["kind"] == "operator" and d.get("is_instance"))
    if is_instance:
        params.append("*const u8" if d["is_const"] else "*mut u8")
    # 集約型の値返しは隠し sret ポインタを第1スタック引数として挿入
    ret = d["ret"]
    sret = ret is not None and ret[0] in ("agg", "arr") \
        and d["kind"] not in ("ctor", "dtor")
    if sret:
        params.append("*mut u8")
    for t in d["params"]:
        try:
            params.append(sigdecode.rust_type(t, "param"))
        except sigdecode.NotRepresentable as e:
            return None, e.category
    if d["kind"] == "ctor":
        ret_s = "*mut u8"
    elif d["kind"] == "dtor":
        ret_s = "()"
    elif sret:
        ret_s = "*mut u8"
    else:
        try:
            ret_s = sigdecode.rust_type(ret, "ret") if ret else "()"
        except sigdecode.NotRepresentable as e:
            return None, e.category
    varargs = ", ..." if d["varargs"] else ""
    text = 'unsafe extern "%s" fn(%s%s) -> %s' % (
        d["rust_abi"], ", ".join(params), varargs, ret_s)
    return text, None


def main():
    data = load_inputs()
    entries = route(data)
    sym_of = data["sym_of"]

    ffi_ok = {}
    ffi_fail = collections.Counter()
    fail_rows = []
    for va in sorted(entries):
        kind, tier = entries[va]
        if kind not in (KIND_RETAINED, KIND_COMPAT):
            continue
        if va not in sym_of:
            cat = "start_known_no_symbol" if va in data["findex"] \
                else "not_a_function_start"
            ffi_fail[cat] += 1
            fail_rows.append({"va": va, "category": cat,
                              "kind": KIND_NAME[kind]})
            continue
        sym, unit, size = sym_of[va]
        if not sym.startswith("?"):
            ffi_fail["no_symbol"] += 1
            fail_rows.append({"va": va, "category": "no_symbol",
                              "kind": KIND_NAME[kind], "symbol": sym[:60]})
            continue
        text, cat = ffi_signature(va, sym)
        if text is None:
            ffi_fail[cat.split(":")[0]] += 1
            fail_rows.append({"va": va, "category": cat,
                              "kind": KIND_NAME[kind], "symbol": sym[:80]})
        else:
            ffi_ok[va] = text

    emit_crate(entries, ffi_ok, data)
    report = build_report(entries, ffi_ok, ffi_fail, data)
    with open(W + "/out/generation_report.json", "w") as fh:
        json.dump(report, fh, indent=1, ensure_ascii=False)
    with open(W + "/out/ffi_failures.jsonl", "w") as fh:
        for r in fail_rows:
            fh.write(json.dumps(r, ensure_ascii=False) + "\n")
    print(json.dumps(report["summary"], indent=1, ensure_ascii=False))


LIB_RS = '''//! 配線用 FFI＋振り分け表（機械生成）。
//!
//! 正典 VA ごとに「どの実体がその関数を担うか」を記録した振り分け表と、
//! 機械語側の実体（保持ユニット／互換イメージの原典コード）を呼ぶための
//! ネイティブ ABI の関数型を提供する。生成器は
//! machine-verify/wiring-ffi/gen_ffi.py。生成ファイルは手で編集しない。
//!
//! 振り分けの種別:
//! - `KIND_GENERATED` (0): gen8 の総通しロワリングが生成した Rust 実装
//! - `KIND_RUST_LEDGER` (1): 台帳で合格した手書き Rust 実装
//! - `KIND_RETAINED` (2): 原典機械語の保持ユニット（tier は gen9 の実効階層）
//! - `KIND_COMPAT` (3): 互換イメージに置かれた原典コード
//!
//! アドレスの解決（VA から実アドレスへの変換）はローダ側の責務であり、
//! このクレートは VA と種別と ABI 型だけを提供する。
//! 集約型を値で返す関数は、隠し sret ポインタを第 1 スタック引数
//! （メソッドでは this の直後）に取る形で型を表し、戻り値はその
//! ポインタ（EAX）とする。これは本体機械語の ret 後始末量との
//! 突き合わせで実証した規則である。
#![allow(dead_code, non_camel_case_types)]

pub mod dispatch;
{ffi_mods}
pub use dispatch::{lookup, Slot, KIND_COMPAT, KIND_GENERATED,
                   KIND_RETAINED, KIND_RUST_LEDGER};
'''

DISPATCH_RS = '''//! 振り分け表と検索（機械生成）。
#![allow(dead_code)]

/// gen8 の総通しロワリングが生成した Rust 実装
pub const KIND_GENERATED: u8 = 0;
/// 台帳で合格した手書き Rust 実装
pub const KIND_RUST_LEDGER: u8 = 1;
/// 原典機械語の保持ユニット
pub const KIND_RETAINED: u8 = 2;
/// 互換イメージの原典コード
pub const KIND_COMPAT: u8 = 3;

/// 振り分け表の1件: (正典 VA, 種別, 保持の実効階層[保持以外は 0])
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slot {
    pub va: u32,
    pub kind: u8,
    pub tier: u8,
}

{chunk_mods}
/// VA から振り分けを引く（表は VA 昇順、塊ごとに二分探索）。
pub fn lookup(va: u32) -> Option<Slot> {
    for chunk in CHUNKS {
        if chunk.is_empty() {
            continue;
        }
        if va < chunk[0].0 || va > chunk[chunk.len() - 1].0 {
            continue;
        }
        if let Ok(i) = chunk.binary_search_by_key(&va, |e| e.0) {
            let (v, kind, tier) = chunk[i];
            return Some(Slot { va: v, kind, tier });
        }
    }
    None
}

/// 表の総件数。
pub fn table_len() -> usize {
    CHUNKS.iter().map(|c| c.len()).sum()
}
'''


def emit_crate(entries, ffi_ok, data):
    src_dir = W + "/crate/src"
    os.makedirs(src_dir, exist_ok=True)
    for old in os.listdir(src_dir):
        os.remove(os.path.join(src_dir, old))
    sym_of = data["sym_of"]
    wrapped = data["wrapped"]

    # ---- 振り分け表（VA 昇順、6000 件ごとに分割） ----
    vas = sorted(entries)
    chunks = [vas[i:i + 6000] for i in range(0, len(vas), 6000)]
    chunk_mods = []
    for ci, chunk in enumerate(chunks):
        lines = ["//! 振り分け表の塊 %d（機械生成）。" % ci,
                 "pub static DISPATCH_%d: &[(u32, u8, u8)] = &[" % ci]
        for va in chunk:
            kind, tier = entries[va]
            lines.append("    (0x%08x, %d, %d)," % (va, kind, tier))
        lines.append("];")
        with open(src_dir + ("/dispatch_data_%d.rs" % ci), "w") as fh:
            fh.write("\n".join(lines) + "\n")
        chunk_mods.append('#[path = "dispatch_data_%d.rs"]\nmod dispatch_data_%d;\nuse dispatch_data_%d::DISPATCH_%d;'
                          % (ci, ci, ci, ci))
    chunks_ref = ", ".join("DISPATCH_%d" % ci for ci in range(len(chunks)))
    disp = DISPATCH_RS.replace("{chunk_mods}",
                               "\n".join(chunk_mods) +
                               "\nstatic CHUNKS: &[&[(u32, u8, u8)]] = &["
                               + chunks_ref + "];")
    with open(src_dir + "/dispatch.rs", "w") as fh:
        fh.write(disp)

    # ---- FFI 型（2000 件ごとに分割） ----
    ffi_vas = sorted(ffi_ok)
    ffi_chunks = [ffi_vas[i:i + 2000]
                  for i in range(0, len(ffi_vas), 2000)]
    ffi_mods = []
    for ci, chunk in enumerate(ffi_chunks):
        lines = ["//! FFI 型の塊 %d（機械生成）。" % ci, ""]
        for va in chunk:
            kind, tier = entries[va]
            sym, unit, _size = sym_of[va]
            name = display_name(sym)
            head = "/// canon 0x%08x" % va
            if name:
                head += " — " + name
            head += "（%s）" % unit
            lines.append(head)
            note = "/// 振り分け: %s" % KIND_NAME[kind]
            if va in wrapped:
                note += "／配置済み保持アドレス: 0x%08x" % wrapped[va]
            lines.append(note)
            lines.append("pub type Fn%08x = %s;" % (va, ffi_ok[va]))
            lines.append("")
        with open(src_dir + ("/ffi_%02d.rs" % ci), "w") as fh:
            fh.write("\n".join(lines) + "\n")
        ffi_mods.append("pub mod ffi_%02d;" % ci)
    with open(src_dir + "/lib.rs", "w") as fh:
        fh.write(LIB_RS.replace("{ffi_mods}", "\n".join(ffi_mods)))
    with open(W + "/crate/Cargo.toml", "w") as fh:
        fh.write('[package]\nname = "fo3-wiring-ffi"\n'
                 'version = "0.1.0"\nedition = "2021"\n\n'
                 '[dependencies]\n')


def build_report(entries, ffi_ok, ffi_fail, data):
    kinds = collections.Counter()
    tiers = collections.Counter()
    for va, (kind, tier) in entries.items():
        kinds[KIND_NAME[kind]] += 1
        if kind == KIND_RETAINED:
            tiers[tier] += 1
    ffi_targets = sum(1 for va, (k, t) in entries.items()
                      if k in (KIND_RETAINED, KIND_COMPAT))
    spine_kinds = collections.Counter()
    for va in data["spine"]:
        if va in entries:
            spine_kinds[KIND_NAME[entries[va][0]]] += 1
        else:
            spine_kinds["NOT_IN_POPULATION"] += 1
    overlap = {
        "generated_and_ledger_pass": len(data["generated"]
                                         & data["ledger_pass"]),
        "generated_and_census": len(data["generated"]
                                    & set(data["census"].keys())),
        "ledger_pass_and_census": len(data["ledger_pass"]
                                      & set(data["census"].keys())),
    }
    summary = {
        "dispatch_entries_total": len(entries),
        "by_kind": dict(kinds),
        "retained_by_tier": {str(k): v for k, v in sorted(tiers.items())},
        "ffi_target_slots": ffi_targets,
        "ffi_generated": len(ffi_ok),
        "ffi_failed": sum(ffi_fail.values()),
        "ffi_failure_categories": dict(ffi_fail),
        "gen8_population_vas": len(data["gen8_pop"]),
        "gen8_rows_without_va": data["gen8_nova_rows"],
        "generated_set": len(data["generated"]),
        "census_functions": len(data["census"]),
        "ledger_pass_vas": len(data["ledger_pass"]),
        "ext_target_vas": len(data["ext_targets"]),
        "wrapped_sample_units": len(data["wrapped"]),
        "spine_vas": len(data["spine"]),
        "spine_by_kind": dict(spine_kinds),
        "source_overlaps": overlap,
    }
    return {"summary": summary}


if __name__ == "__main__":
    main()
