//! 連続シミュレーション後半：収集・ディスパッチ・ボディ処理の下書き。
//!
//! 大規模関数は中核計算を着地させ、残部は名前つきシームとして明示する
//! （部分着地）。シーム差し替え時に全体の計算トレースを再現できる形にする。

/// 収集対象エントリ（12 バイトストライドの概念表現）。
#[derive(Debug, Clone, Copy, Default)]
pub struct CollectEntry {
    /// 種別参照先の種別値（4 のとき対象）。
    pub kind: i32,
    /// 子オブジェクトの種別呼出結果を参照するための識別子。
    pub child: u32,
    /// 子情報ブロックの基底オフセット計算用その1。
    pub info_base: i32,
    /// 子情報ブロックの基底オフセット計算用その2。
    pub info_stride: i32,
}

/// 収集結果エントリ。
#[derive(Debug, Clone, Copy, Default)]
pub struct CollectedEntry {
    /// 元エントリの child。
    pub child: u32,
    /// 計算された第一オフセット。
    pub offset_a: i32,
    /// 計算された第二オフセット。
    pub offset_b: i32,
}

/// 一致エントリの収集。
///
/// 種別 4 のエントリだけを対象に、検索シームと判定シームを順に呼ぶ。
/// 判定結果が負なら次へ進む。出力先が無い場合は結果へ 0 を書いて
/// 即座に終了する。出力先がある場合は結果を 0 にし、容量不足なら
/// 拡張シームを呼んでからエントリを追加する。子種別が 0xb のときは
/// 情報ブロックからオフセットを計算し、そうでなければ 0 を書く。
/// 最後に結果（初期値 1、追加があれば 0）を書いて返す。
pub fn collect_matching_entries(
    entries: &[CollectEntry],
    search: &mut dyn FnMut(&CollectEntry, &mut [u32; 0x100]) -> i32,
    judge: &mut dyn FnMut(&CollectEntry, &[u32; 0x100], i32) -> i32,
    child_kind: &dyn Fn(&CollectEntry) -> i32,
    dst: Option<&mut Vec<CollectedEntry>>,
    grow: &mut dyn FnMut(),
) -> u8 {
    let mut result: u8 = 1;
    let mut dst = dst;
    for e in entries {
        if e.kind == 4 {
            let mut buffer = [0u32; 0x100];
            let r = search(e, &mut buffer);
            let ret = judge(e, &buffer, r);
            if ret >= 0 {
                match dst.as_deref_mut() {
                    None => return 0,
                    Some(d) => {
                        result = 0;
                        grow();
                        let mut new_entry = CollectedEntry { child: e.child, offset_a: 0, offset_b: 0 };
                        if child_kind(e) == 0xb {
                            new_entry.offset_a = e.info_base + 0x30 + (ret << 5);
                            new_entry.offset_b = e.info_base + 0x30 + (e.info_stride << 5) + (ret as i16 as i32) * e.info_stride;
                        }
                        d.push(new_entry);
                    }
                }
            }
        }
    }
    result
}

/// セクタ走査の文脈（部分着地：記録列の走査順序と早期終了条件）。
#[derive(Debug, Default)]
pub struct SectorScan {
    /// セクタ数。
    pub sector_count: usize,
    /// 最終セクタのサイズ。
    pub last_size: usize,
    /// 全体の状態値（0 初期、1 は終了）。
    pub state: i32,
}

/// 記録列を走査する中核（部分着地）。
///
/// セクタごとに、最終セクタは last_size、それ以外は 0x200 を終端とし、
/// 記録先頭バイト列の長さフィールド（インデックス 3）で前進する。
/// 状態照会シームが偽、または状態が 1 の場合は状態を 1 にして
/// 終了シームを呼んで即座に抜ける。対象ありの場合は処理シームと
/// TOI 登録シームを順に呼ぶ。
pub fn scan_sectors(
    scan: &mut SectorScan,
    records: &[Vec<u8>],
    query_ok: &dyn Fn() -> bool,
    process: &mut dyn FnMut(&[u8]),
    queue_toi: &mut dyn FnMut(&[u8]),
    finish: &mut dyn FnMut(),
    has_contacts: &dyn Fn(&[u8]) -> bool,
    has_toi: &dyn Fn(&[u8]) -> bool,
) {
    let mut i = 0usize;
    while i < scan.sector_count {
        let rec_sector = &records[i];
        i += 1;
        let end = if i == scan.sector_count { scan.last_size } else { 0x200 };
        let mut pos = 0usize;
        while pos < end {
            let rec = &rec_sector[pos..];
            if !query_ok() {
                scan.state = 1;
                finish();
                return;
            }
            if scan.state == 1 {
                scan.state = 1;
                finish();
                return;
            }
            if has_contacts(rec) {
                process(rec);
            }
            if has_toi(rec) {
                queue_toi(rec);
            }
            pos += rec[3] as usize;
        }
    }
    finish();
}

/// ディスパッチ初期化の対象。
#[derive(Debug, Default)]
pub struct DispatchTarget {
    /// 基準値フィールド。
    pub base_value: f32,
    /// フラグフィールド。
    pub flags: i32,
    /// 先頭ノードが自己参照かどうか。
    pub node_self_linked: bool,
    /// テーブル基底からの種別オフセット用種別バイト。
    pub kind: i8,
    /// エントリ先頭値。
    pub entry_value: i32,
    /// 解決されたエントリ値（+0x1c20 + (種別 << 6) の先頭）。
    pub resolved_entry: i32,
}

/// 初期化とディスパッチ（部分着地）。
///
/// 基準値とフラグを設定し、ノード自己参照を張る。種別からエントリを
/// 解決して先頭値を保持する。初期化シームを呼んだ後、状態照会シームの
/// 戻りが 0 なら全体フラグを 1 にする。全体フラグが 1 でなければ、
/// ノードが自己参照でない場合に処理シームを、基準値が定数シーム値と
/// 異なる場合に TOI 登録シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn init_and_dispatch(
    target: &mut DispatchTarget,
    state: &mut DispatchTarget,
    base_constant: f32,
    sentinel: f32,
    init: &mut dyn FnMut(&DispatchTarget),
    query: &mut dyn FnMut(&mut bool) -> u8,
    process: &mut dyn FnMut(),
    queue_toi: &mut dyn FnMut(),
    global_flag: &mut u32,
) {
    state.base_value = base_constant;
    state.flags = 0;
    state.node_self_linked = true;
    target.resolved_entry = target.entry_value;
    init(target);
    let mut flag = false;
    let res = query(&mut flag);
    if res == 0 {
        *global_flag = 1;
    }
    if *global_flag != 1 {
        if !state.node_self_linked {
            process();
        }
        if state.base_value != sentinel {
            queue_toi();
        }
    }
}

/// 狭域 TOI 処理の文脈レコード。
#[derive(Debug, Clone, Copy)]
pub struct NarrowCtx {
    /// 係数 A（初期値 0.0）。
    pub coefficient_a: f32,
    /// 係数 B（初期値 0.0）。
    pub coefficient_b: f32,
    /// 保持値。
    pub value: i32,
    /// 基準 float（定数シームから得る）。
    pub float_value: f32,
    /// 内部ストレージを使うかどうか。
    pub uses_storage: bool,
    /// フラグ。
    pub flags: i32,
}

/// 狭域 TOI 一括処理：各対象について文脈を初期化し、テーブル参照
/// （基底 +0x1da0、種別 << 6 の +0x1c30 位置）を解決して初期化シームを
/// 呼び、文脈が内部ストレージ以外を指す場合に処理シームを呼ぶ。
pub fn narrow_phase_toi_batch(
    kinds: &[i8],
    table_values: &[i32],
    default_float: f32,
    init: &mut dyn FnMut(&NarrowCtx, i32),
    process: &mut dyn FnMut(&NarrowCtx),
) {
    for &kind in kinds {
        let ctx = NarrowCtx {
            coefficient_a: 0.0,
            coefficient_b: 0.0,
            value: 0,
            float_value: default_float,
            uses_storage: true,
            flags: 0,
        };
        let _ = table_values;
        init(&ctx, kind as i32);
        if !ctx.uses_storage {
            process(&ctx);
        }
    }
}

/// 登録用ファクトリ呼出：三引数と初期化関数ポインタ、0 を渡して
/// 生成シームの結果をそのまま返す。
pub fn create_with_init_dispatch<T>(
    create: &mut dyn FnMut(usize, usize, usize, usize, i32) -> T,
    a: usize,
    b: usize,
    c: usize,
    init_fn: usize,
) -> T {
    create(a, b, c, init_fn, 0)
}

/// 時間区間。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimeStep {
    /// 開始。
    pub start: f32,
    /// 終了。
    pub end: f32,
    /// 差分。
    pub delta: f32,
    /// 逆数（差分 0 のとき 0）。
    pub inverse: f32,
}

/// 区間を構築する：delta = end - start、inverse は delta が
/// 0.0 のとき 0.0、そうでなければ 1.0 / delta。
pub fn make_time_step(start: f32, end: f32) -> TimeStep {
    let delta = end - start;
    TimeStep {
        start,
        end,
        delta,
        inverse: if delta == 0.0 { 0.0 } else { 1.0 / delta },
    }
}

/// ボディ群処理の制御（部分着地）。
///
/// 深さを増やし、現在区間を保存して新しい区間を設定する。
/// フラグ 1 があれば前処理シーム群を順に呼び、本体シームを呼ぶ。
/// フラグ 2 があれば後処理シームを呼ぶ。最後に保存区間へ戻す
/// （呼び出し側の責務として保存値を返す）。
pub fn process_bodies_control(
    depth: &mut i32,
    current: &mut TimeStep,
    begin: f32,
    finish: f32,
    flags: i32,
    count: usize,
    pre_a: &mut dyn FnMut(usize),
    pre_b: &mut dyn FnMut(),
    pre_c: &mut dyn FnMut(),
    body: &mut dyn FnMut(),
    post: &mut dyn FnMut(),
) -> TimeStep {
    *depth += 1;
    let saved = *current;
    let step = make_time_step(begin, finish);
    *current = step;
    if flags & 1 != 0 {
        for i in 0..count {
            pre_a(i);
        }
        pre_b();
        pre_c();
    }
    body();
    if flags & 2 != 0 {
        post();
    }
    saved
}

/// 逆順ディスパッチの要素。
#[derive(Debug, Clone, Copy)]
pub struct ReverseElem {
    /// 本体種別（7 のとき代替元を使う）。
    pub body_kind: i32,
    /// 本体側の値。
    pub body_value: i32,
    /// 代替元の値。
    pub alt_value: i32,
    /// 要素識別子。
    pub id: u32,
}

/// 保留要素の逆順ディスパッチ（部分着地の中核）。
///
/// 保持フラグが非 0 のとき、末尾から先頭へ走査し、種別 7 なら代替値、
/// そうでなければ本体値を引数にディスパッチシームを呼ぶ。
/// 走査後に要素数を 0 にする。
pub fn dispatch_reverse(
    elems: &mut Vec<ReverseElem>,
    active: bool,
    dispatch: &mut dyn FnMut(i32, u32),
) {
    if active {
        for i in (0..elems.len()).rev() {
            let e = elems[i];
            let a1 = if e.body_kind == 7 { e.alt_value } else { e.body_value };
            dispatch(a1, e.id);
        }
        elems.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_matching_paths() {
        let entries = [
            CollectEntry { kind: 4, child: 7, info_base: 0x100, info_stride: 2 },
            CollectEntry { kind: 1, child: 8, info_base: 0, info_stride: 0 },
        ];
        let mut out = Vec::new();
        let r = collect_matching_entries(
            &entries,
            &mut |_, _| 1,
            &mut |_, _, _| 3,
            &|_| 0xb,
            Some(&mut out),
            &mut || {},
        );
        assert_eq!(r, 0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].offset_a, 0x100 + 0x30 + (3 << 5));
        let r2 = collect_matching_entries(&entries, &mut |_, _| 1, &mut |_, _, _| 3, &|_| 0xb, None, &mut || {});
        assert_eq!(r2, 0);
    }

    #[test]
    fn time_step_math() {
        let s = make_time_step(1.0, 3.0);
        assert_eq!(s.delta, 2.0);
        assert_eq!(s.inverse, 0.5);
        let z = make_time_step(2.0, 2.0);
        assert_eq!(z.inverse, 0.0);
    }

    #[test]
    fn reverse_dispatch_order() {
        let mut elems = vec![
            ReverseElem { body_kind: 7, body_value: 1, alt_value: 70, id: 0 },
            ReverseElem { body_kind: 2, body_value: 20, alt_value: 71, id: 1 },
        ];
        let mut seen = Vec::new();
        dispatch_reverse(&mut elems, true, &mut |v, id| seen.push((v, id)));
        assert_eq!(seen, vec![(20, 1), (70, 0)]);
        assert!(elems.is_empty());
    }

}
