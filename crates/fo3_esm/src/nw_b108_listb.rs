// B108 下書き（分割後半）。
use crate::nw_b108_list::StandInInit;
pub fn stand_in_reset(v: &mut StandInInit) {
    v.b0 = 0;
    v.b1 = 0;
    v.b2 = 0;
    v.v4 = 0;
    v.v8 = 0;
    v.vc = 0;
}

/// VA 0049e090（部分着地）: 派生オブジェクトのコンストラクタ。
/// part/pair の確保はシーム、スカラ初期値は正典どおり。
#[derive(Clone, Copy)]
pub struct DerivedInit {
    pub unk28: f32,
    pub kind: i32,
    pub unk20: i32,
    pub unk24: i32,
}

/// VA 0049e090 のスカラ部。
pub fn derived_init_scalars() -> DerivedInit {
    DerivedInit { unk28: -1.0, kind: 0x37, unk20: 0, unk24: 0 }
}

/// VA 0049a420: ポインタ 3 つを 0、フラグ 3 つを false にするコンストラクタのスカラ部。
#[derive(Clone, Copy, Default)]
pub struct PtrFlagsInit {
    pub flag60: bool,
    pub flag5f: bool,
    pub flag5c: bool,
}

/// VA 0049a420 の本体（ポインタ部はモデルでは None が対応）。
pub fn ptr_flags_init_new() -> PtrFlagsInit {
    PtrFlagsInit::default()
}

/// VA 0048ec10: グローバル三つ組でフィールドを埋めて自分を返す初期化。
pub fn self_init_with_globals(
    fields: &mut [i32; 5],
    globals: [i32; 3],
) {
    fields[0] = 0;
    fields[1] = 0;
    fields[2] = globals[0];
    fields[3] = globals[1];
    fields[4] = globals[2];
}

/// VA 0049f170: 名前ホルダが存在し、その長さが非ゼロなら true。
pub fn name_present(name_len: Option<usize>) -> bool {
    match name_len {
        Some(len) => len > 0,
        None => false,
    }
}

/// VA 0049cb60: count 個の要素の m_8 を全て 0 にする。
pub fn clear_slot8(items: &mut [i32]) {
    for item in items.iter_mut() {
        *item = 0;
    }
}

/// VA 0049f010: チャンク種別が 0x4e4f4349 のときだけ取込シームを呼んで true。
pub fn chunk_accept(chunk_type: Option<u32>, accept: &mut dyn FnMut()) -> bool {
    match chunk_type {
        None => false,
        Some(t) => {
            if t == 0x4e4f4349 {
                accept();
                return true;
            }
            false
        }
    }
}

/// VA 0049eff0: 初期化シームの後、種別 0x4e4f4349 を writer シームへ書く。
pub fn icon_write(init: &mut dyn FnMut(), write_kind: &mut dyn FnMut(u32)) {
    init();
    write_kind(0x4e4f4349);
}

/// VA 0049f700: 名前ポインタが無い場合は既定名で、ある場合はそれで sink を呼ぶ。
pub fn name_invoke(name: Option<&str>, default_name: &'static str, sink: &mut dyn FnMut(&str)) {
    match name {
        None => sink(default_name),
        Some(p) => sink(p),
    }
}

/// VA 0049f7c0 / 0049ec80（部分着地）: 自分を親として子オブジェクトを作る。
/// 生成はシーム。
pub fn child_from_parent<T, U>(parent: T, make: &mut dyn FnMut(T) -> U) -> U {
    make(parent)
}

/// VA 004931f0: テーブルエントリへ 4 値を順に格納する。
pub fn table_entry_store(entry: &mut [u32; 4], values: [u32; 4]) {
    entry[0] = values[0];
    entry[1] = values[1];
    entry[2] = values[2];
    entry[3] = values[3];
}

/// VA 0049c400: キュー参照を大域キューへ積み、カウンタを 1 減らす。
pub fn queue_push_global(counter: &mut i32, push: &mut dyn FnMut()) {
    push();
    *counter -= 1;
}

/// VA 0049c5d0: キュー参照を所有者のキューへ積む。
pub fn queue_push_owned(push: &mut dyn FnMut()) {
    push();
}

/// VA 0049cf90: data の value78 を読み、3 引数シームへ渡す。
pub fn forward_value78(data_value78: u32, first: u32, second: u32, call: &mut dyn FnMut(u32, u32, u32)) {
    let value = data_value78;
    call(first, value, second);
}

/// VA 0049cac0: kind が 1..=3 のときだけ offset を加えて丸めシームへ、それ以外は 0.0。
pub fn kind_offset_round(kind: i32, offset: f32, value: f32, round: &mut dyn FnMut(f32, i32) -> f32) -> f32 {
    match kind {
        1 | 2 | 3 => {
            let value = value + offset;
            round(value, 1)
        }
        _ => 0.0,
    }
}

/// VA 0048ef90: 相違判定。相手が無い・数が違う・名前部が違う・要素列が違う、の順に true。
pub fn differs(
    count: usize,
    other: Option<(usize, bool, &[i32])>,
    name_differs: bool,
    elements: &[i32],
) -> bool {
    let (other_count, other_name_differs, other_elements) = match other {
        None => return true,
        Some(v) => v,
    };
    let _ = other_name_differs;
    if count != other_count {
        return true;
    }
    if name_differs {
        return true;
    }
    if count == 0 || elements[..count] == other_elements[..count] {
        return false;
    }
    true
}

/// VA 0049e290: リスト節点の非ゼロ先頭フィールドを数え、count*8+2 を返す（部分着地：
/// 節点辿りはモデル化リストで代替）。
pub fn count_nodes_times8_plus2(nodes: &[i32]) -> i32 {
    let mut count = 0i32;
    for n in nodes {
        if *n != 0 {
            count += 1;
        }
    }
    count * 8 + 2
}

/// VA 00493d10: 先頭節点から順に 1<<index（index は 1 始まり）を書き込む。
pub fn assign_shifted_flags(targets: &mut [u32]) {
    let mut index = 1u32;
    for t in targets.iter_mut() {
        *t = 1u32 << index;
        index += 1;
    }
}

/// VA 0049e050（部分着地）: リストからキー 3 のエントリを引き、その part の値を読む。
/// 値取得はシーム。
pub fn small_value_from_list(
    entry_value: Option<i32>,
    read_part: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    let mut value = 0;
    if let Some(entry) = entry_value {
        value = read_part(entry);
    }
    value
}

/// VA 00494150: 大域ポインタがあれば後片付けシームを呼び、再確認して
/// まだあれば解放シームを呼んで 0 にする（呼び出しは 2 つ別々）。
pub fn release_global_once(
    present: &mut bool,
    cleanup: &mut dyn FnMut(),
    release: &mut dyn FnMut(),
) {
    if *present {
        cleanup();
        if *present {
            release();
            *present = false;
        }
    }
}

/// VA 00491eb0: 状態があるときだけ部品のクリーンアップを呼び、使用量を 0 にする。
pub fn state_cleanup_short(active: bool, used: &mut i32, cleanup: &mut dyn FnMut()) {
    if active {
        cleanup();
        *used = 0;
    }
}

/// VA 00491e00: 状態があるとき部品クリーンアップ後、ポインタ群と 3 要素配列を 0 にする。
pub fn state_cleanup_full(
    active: bool,
    ptrs: &mut [i32; 3],
    arr: &mut [i32; 3],
    cleanup: &mut dyn FnMut(),
) {
    if active {
        cleanup();
        ptrs[0] = 0;
        ptrs[1] = 0;
        ptrs[2] = 0;
        for i in 0..3 {
            arr[i] = 0;
        }
    }
}
