//! 表・ハンドル・初期化の下書き。

/// 第2引数に16を加えて返す（第1引数は不使用）。
pub fn add_sixteen(_unused: i32, value: i32) -> i32 {
    value + 0x10
}

/// ポインタ値に16を加えて返す（第1引数は不使用）。
pub fn offset_pointer_by_sixteen(_unused: i32, ptr: usize) -> usize {
    ptr + 16
}

/// グローバル初期化対象の保持体（シーム: グローバル実体と初期化呼び出し先）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GlobalInitTarget {
    /// グローバルへの参照トークン。
    pub global_ref: usize,
}

/// グローバルで初期化する: 初期化関数を値で呼び、保持先へグローバルトークンを設定し、自身の識別値を返す。
pub fn initialize_with_global(
    target: &mut GlobalInitTarget,
    self_id: usize,
    value: i32,
    global_token: usize,
    init: &mut dyn FnMut(i32),
) -> usize {
    init(value);
    target.global_ref = global_token;
    self_id
}

/// 階層オブジェクトの初期化体。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct HierarchyInit {
    /// 第1サブオブジェクト初期化済みか（シーム: 実際の初期化はサブ側）。
    pub sub_a_initialized: bool,
    /// 領域28。
    pub field28: i32,
    /// 領域2c。
    pub field2c: i32,
    /// 領域1cのバイト。
    pub byte1c: u8,
    /// 領域18（初期値-1）。
    pub field18: i32,
    /// 先頭ワード（初期値0）。
    pub word00: i32,
}

/// 初期化: サブA初期化、サブB生成(0,1)、各領域へ 0,0,0,-1,0 の順に設定する。
pub fn init_hierarchy(obj: &mut HierarchyInit, create_sub_b: &mut dyn FnMut(i32, i32)) {
    obj.sub_a_initialized = true;
    create_sub_b(0, 1);
    obj.field28 = 0;
    obj.field2c = 0;
    obj.byte1c = 0;
    obj.field18 = -1;
    obj.word00 = 0;
}

/// 基底付きオブジェクトの生成記録。
#[derive(Debug, Clone, PartialEq)]
pub struct BasedObject {
    /// 基底へ渡した2値。
    pub base_args: (i32, i32),
    /// 仮想テーブル差し替え済みか（シーム: テーブル実体は配置側）。
    pub vtable_set: bool,
    /// 領域8（初期値7）。
    pub field8: i32,
}

/// 基底を2値で構築し、テーブルを設定し、領域8へ7を書く。
pub fn construct_based(a: i32, b: i32) -> BasedObject {
    BasedObject { base_args: (a, b), vtable_set: true, field8: 7 }
}

/// 出力既定値の初期化対象。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct OutputDefaults {
    /// 出力領域00。
    pub out00: u16,
    /// 出力領域02。
    pub out02: u16,
    /// 出力領域04。
    pub out04: u16,
    /// 逆長さ計算の出力先（8バイト分オフセット位置を模す値群）。
    pub inverse_lengths: [f32; 4],
}

/// 出力既定値を初期化する: フラグ領域を0にし、出力3領域を0xffffにし、葉ノード+0x20から逆長さを計算し（シーム）、出力+0x20の位置を返す。
pub fn init_output_defaults(
    flags_word: &mut u16,
    out: &mut OutputDefaults,
    leaf_values: &[f32; 4],
    compute_inverse: &dyn Fn(&[f32; 4]) -> [f32; 4],
) -> usize {
    *flags_word = 0;
    out.out00 = 0xffff;
    out.out02 = 0xffff;
    out.out04 = 0xffff;
    out.inverse_lengths = compute_inverse(leaf_values);
    0x20
}

/// ハンドル表。
#[derive(Debug, Clone, PartialEq)]
pub struct HandleTable {
    /// 3本のハンドル。
    pub handles: [u16; 3],
    /// 状態領域へのオフセット（戻り値用、0x20相当位置を模す）。
    pub state_offset: usize,
}

/// ハンドルを解放する: 0xffffでないハンドルについてコールバックを呼び、その後0xffffへ戻す。最後に状態領域の位置を返す。
pub fn release_handles(
    table: &mut HandleTable,
    callback: &mut dyn FnMut(u16, usize),
    context: usize,
) -> usize {
    for index in 0..3 {
        let handle = table.handles[index];
        if handle != 0xffff {
            callback(handle, context);
            table.handles[index] = 0xffff;
        }
    }
    table.state_offset
}

/// ハンドル解放への転送（引数順は a1を先頭にそのまま）。
pub fn forward_release_handles(
    a1: i32,
    a2: &mut HandleTable,
    callback: &mut dyn FnMut(u16, usize),
    context: usize,
) -> usize {
    let _ = a1;
    release_handles(a2, callback, context)
}

/// 保持オブジェクトの生成（シーム: 確保はスレッド局所ヒープ、文字列コピーは補助関数）。
#[derive(Debug, Clone, PartialEq)]
pub struct CreatedObject {
    /// 領域0c。
    pub f0c: u16,
    /// 領域0e。
    pub f0e: u16,
    /// 領域10。
    pub f10: u16,
    /// 値領域08。
    pub f08: i32,
    /// サイズ領域04（0x28固定）。
    pub f04: u16,
    /// 領域06（1固定）。
    pub f06: u16,
    /// コピーされた文字列データ。
    pub copied: Vec<u8>,
}

/// 0x28バイト確保し、0xffff×3・値・0x28・1 を順に設定し、文字列先頭+0x20からコピーして返す。
pub fn create_return_object(value: i32, source: &[u8], copied_out: &mut Vec<u8>) -> CreatedObject {
    let payload = if source.len() > 0x20 { &source[0x20..] } else { &[][..] };
    copied_out.extend_from_slice(payload);
    CreatedObject { f0c: 0xffff, f0e: 0xffff, f10: 0xffff, f08: value, f04: 0x28, f06: 1, copied: payload.to_vec() }
}

/// オブジェクト初期化後に+0x40の位置を返す。対象が無ければNone相当として0を返す（原典は条件内でのみ返す）。
pub fn init_and_get_offset(object: Option<&mut dyn FnMut()>) -> usize {
    match object {
        Some(init) => {
            init();
            0x40
        }
        None => 0,
    }
}

/// エントリ群のリセット対象。
#[derive(Debug, Clone, PartialEq)]
pub struct ResetEntry {
    /// エージェント数。
    pub num_agents: i32,
    /// エージェントの所有者オフセット群。
    pub agent_offsets: Vec<u16>,
}

/// エントリのリセット: 各エージェントについてオフセットが0xffffでなければ管理側リセットを呼び、件数を0にし、ヘッダ件数も0にし、次のエントリ位置（+1）を返す。
/// 注意: 原典トレースでは戻りはループ内にあるため、エージェントが1つ以上あれば最初の反復で処理が完結する形。本下書きはトレース順序どおり最初の反復後に件数クリアと戻りを行う。
pub fn reset_entry_agents(
    header_count: &mut i32,
    entry: &mut ResetEntry,
    reset_agent: &mut dyn FnMut(u16),
) -> i32 {
    if entry.num_agents > 0 {
        let id = entry.agent_offsets[0];
        if id != 0xffff {
            reset_agent(id);
        }
        entry.num_agents = 0;
        *header_count = 0;
    }
    1
}

/// 削除用ラッパ付きオブジェクト（構築フラグで後始末が変わる）。
#[derive(Debug, Clone, PartialEq)]
pub struct DeletingWrapper {
    /// テーブル設定済みか。
    pub vtable_set: bool,
    /// 後始末が呼ばれたか。
    pub cleanup_called: bool,
}

/// テーブルを設定し、構築フラグの下位1ビットが立っていれば後始末を呼ぶ。
pub fn construct_deleting_wrapper(flag: u8) -> DeletingWrapper {
    let mut w = DeletingWrapper { vtable_set: true, cleanup_called: false };
    if flag & 1 != 0 {
        w.cleanup_called = true;
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets() {
        assert_eq!(add_sixteen(999, 7), 23);
        assert_eq!(offset_pointer_by_sixteen(0, 0x1000), 0x1010);
    }
    #[test]
    fn release_handles_skips_empty() {
        let mut t = HandleTable { handles: [5, 0xffff, 7], state_offset: 0x20 };
        let mut seen = Vec::new();
        let r = release_handles(&mut t, &mut |h, _| seen.push(h), 0);
        assert_eq!(seen, vec![5, 7]);
        assert_eq!(t.handles, [0xffff, 0xffff, 0xffff]);
        assert_eq!(r, 0x20);
    }
    #[test]
    fn init_defaults_sets_ffff() {
        let mut flags = 9u16;
        let mut out = OutputDefaults::default();
        let pos = init_output_defaults(&mut flags, &mut out, &[1.0, 2.0, 3.0, 4.0], &|v| *v);
        assert_eq!(flags, 0);
        assert_eq!((out.out00, out.out02, out.out04), (0xffff, 0xffff, 0xffff));
        assert_eq!(pos, 0x20);
    }
    #[test]
    fn deleting_wrapper_flag() {
        assert!(construct_deleting_wrapper(1).cleanup_called);
        assert!(!construct_deleting_wrapper(0).cleanup_called);
        assert_eq!(construct_based(1, 2).field8, 7);
    }
}
