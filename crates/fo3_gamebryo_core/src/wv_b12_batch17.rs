//! バッチ17: 読み込み（ブロック枠付き）、リセット 2 形、検出と並べ替え。

/// VA 00760390 の読み込み状態。
#[derive(Default)]
pub struct LoadState390 {
    pub f134: u32, pub f135: u32, pub f168: u32, pub f170: u32, pub f174: u32,
    pub f158: u32, pub f108: u32, pub f1da: u32, pub f0fc: [f32; 3], pub f0dc: u32,
    pub f13d: u32, pub f144: u32, pub f140: u32, pub scale: f32, pub saved_byte: u32,
    pub position: [f32; 3], pub f13c: u32, pub f160: u32, pub f1bc: u32,
    pub f0e0: u32, pub f188: u32, pub f189: u32, pub f0d8: u32, pub f18b: u32,
    pub f164: u32, pub first_ref: u32, pub extra_refs: Vec<u32>,
}

/// VA 00760390 のストリーム見え方。
pub struct LoadStream390 {
    pub active: bool,
    pub version: u32,
    pub context: Option<(u32, String, u32, u32)>, // (id, 説明, 版数, 種別)
}

/// VA 00760390: ブロック枠付きの読み込み。タグ検証と末尾の過不足検査を行い、
/// 版数で分岐しながらフィールドと参照リストを読む。
#[allow(clippy::too_many_arguments)]
pub fn load_with_block_frame(
    state: &mut LoadState390,
    flags: u32,
    old_flags: u32,
    object: usize,
    object_is_player: bool,
    stream: &LoadStream390,
    mut cast_actor: impl FnMut(usize) -> usize,
    mut load_base: impl FnMut(u32, u32, usize),
    mut read: impl FnMut(u32) -> u32,
    mut read_ref: impl FnMut() -> u32,
    mut read_float: impl FnMut() -> f32,
    mut position: impl FnMut() -> u32,
    mut skip: impl FnMut(u32),
    mut error: impl FnMut(i32, u32, u32),
    mut prepare: impl FnMut(usize),
    mut actor_clear: impl FnMut(usize, i32),
    mut object_cell: impl FnMut(usize) -> Option<usize>,
    mut is_third_person: impl FnMut() -> bool,
    mut cell_first: impl FnMut(usize) -> Option<usize>,
    mut actor_set_cell: impl FnMut(usize, usize),
    mut set_scale: impl FnMut(f32),
    mut set_saved_byte: impl FnMut(u32),
    mut update_actor: impl FnMut(usize),
    mut temp_cycle: impl FnMut(),
    mut apply_extra: impl FnMut(usize, u32),
    mut register_refs: impl FnMut(u32, usize),
    extra_value: u32,
    refs_value: u32,
) {
    let actor = cast_actor(object);
    load_base(flags, old_flags, object);
    let mut block_size: u32 = 0;
    let mut block_start: u32 = 0;
    if stream.active {
        let tag = read(4);
        if tag != 0x424c_4f4b {
            match &stream.context {
                Some((id, _desc, version, kind)) => {
                    error(0, *id, *kind);
                    let _ = version;
                }
                None => {
                    error(1, stream.version, 0);
                }
            }
        }
        block_start = position();
        block_size = read(2);
    }
    state.f134 = read(1);
    state.f135 = read(1);
    if stream.version >= 0x34 {
        state.f168 = read(1);
        state.f170 = read(4);
    }
    if stream.version >= 0x4d {
        state.f174 = read(4);
    }
    if (flags & 0x20) != 0 || (old_flags & 0x20) != 0 {
        prepare(object);
        actor_clear(actor, 0);
        if let Some(mut cell) = object_cell(object) {
            if object_is_player && !is_third_person() {
                cell = match cell_first(cell) {
                    Some(c) => c,
                    None => 0,
                };
            }
            if cell != 0 {
                actor_set_cell(actor, cell);
            }
        }
    }
    state.f158 = read_ref();
    state.f108 = read(4);
    state.f1da = read(1);
    if stream.version < 0x18 {
        let _ = read(1);
    }
    state.f0fc = [read_float(), read_float(), read_float()];
    state.f0dc = read(4);
    state.f13d = read(1);
    state.f144 = read(1);
    state.f140 = read_ref();
    let scale = read_float();
    state.scale = scale;
    let saved_byte = read(1);
    state.saved_byte = saved_byte;
    let position_value = [read_float(), read_float(), read_float()];
    set_scale(scale);
    set_saved_byte(saved_byte);
    state.position = position_value;
    let flag = read(1);
    if flag == 0 {
        let to_update = cast_actor(object);
        update_actor(to_update);
    } else if (flags & 4) == 0 && stream.version < 0x2f {
        let byte = read(1);
        if byte != 0 {
            temp_cycle();
        }
    }
    state.f13c = flag;
    if (flags & 0x1000_0000) != 0 {
        apply_extra(object, extra_value);
    }
    state.f160 = read_ref();
    state.f1bc = read_ref();
    register_refs(refs_value, actor);
    if stream.version >= 0x45 {
        state.f0e0 = read(1);
    }
    if stream.version >= 0x49 {
        state.f188 = read(1);
        state.f189 = read(1);
    }
    if stream.version >= 0x65 {
        if stream.version < 0x68 {
            skip(4);
        }
        state.f0d8 = read(4);
        if stream.version < 0x68 {
            skip(4);
        }
        let list_count = read(2);
        for _ in 0..list_count {
            let r = read_ref();
            if r != 0 {
                if state.first_ref != 0 {
                    state.extra_refs.insert(0, state.first_ref);
                    state.first_ref = r;
                } else {
                    state.first_ref = r;
                }
            }
        }
    }
    if stream.version >= 0x6d {
        state.f18b = read(1);
    }
    if stream.version >= 0x71 {
        state.f164 = read_ref();
    }
    if stream.active {
        let end = position();
        let expect = block_start.wrapping_add(block_size);
        if end > expect {
            error(2, end.wrapping_sub(block_size).wrapping_sub(block_start), stream.version);
        } else if end < expect {
            error(3, block_size.wrapping_sub(end).wrapping_add(block_start), stream.version);
        }
    }
}

/// VA 00760a90 / 00761220 共通のリセット対象フィールド群。
#[derive(Default)]
pub struct ResetFields {
    pub f134: i32, pub f140: i32, pub f144: i32, pub f158: i32, pub f15c: i32,
    pub f124: i32, pub f125: i32, pub f0d8: f32, pub f0dc: f32, pub f135: i32,
    pub f170: f32, pub f058: i32, pub f1da: i32, pub f108: i32, pub f168: i32,
    pub f16c: i32, pub f174: f32, pub f184: i32, pub f0a4: f32, pub f180: i32,
    pub f0e0: i32, pub f188: i32, pub f189: i32, pub f17c: i32, pub f068: i32,
    pub f18a: i32, pub f198: f32, pub f1a8: i32, pub f234: f32, pub f190: i32,
    pub f244: i32, pub f238: f32, pub f23c: f32, pub f22a: i32, pub f22c: i32,
    pub f0e1: i32, pub f19c: i32, pub f19d: i32, pub f1a4: i32, pub f110: i32,
    pub f248: i32, pub f24c: i32, pub f250: i32, pub f10c: i32, pub f194: i32,
    pub f1c4: [f32; 3],
}

/// VA 00760a90: リセット。フラグで前段を行い、ストリームの大域値が 0 の間は
/// 全フィールドの初期化（リスト 2 件の消去と末尾リストの破棄を含む）を行う。
#[allow(clippy::too_many_arguments)]
pub fn reset_object(
    f: &mut ResetFields,
    flags: u32,
    object: usize,
    has_reference: bool,
    stream_counter: i32,
    has_extra: bool,
    tail_list: &mut Option<usize>,
    mut cast_actor: impl FnMut(usize) -> usize,
    mut reset_base: impl FnMut(u32, usize),
    mut actor_clear: impl FnMut(usize, i32),
    mut apply_a: impl FnMut(i32, i32),
    mut apply_b: impl FnMut(i32),
    mut apply_c: impl FnMut(i32),
    mut apply_d: impl FnMut(i32),
    mut apply_extra: impl FnMut(usize),
    mut register_refs: impl FnMut(usize),
    mut actor_note: impl FnMut(usize),
    mut actor_final: impl FnMut(usize, i32, i32, i32),
    mut clear_list: impl FnMut(i32),
    mut note_call: impl FnMut(i32),
    mut free_node: impl FnMut(usize),
) {
    let actor = cast_actor(object);
    reset_base(flags, object);
    if (flags & 0x20) != 0 {
        if has_reference {
            actor_clear(actor, 0);
        }
        apply_a(0, 0);
        apply_b(0);
        apply_c(0);
        apply_d(0);
        f.f16c = 0;
    }
    if stream_counter == 0 {
        if (flags & 0x1000_0000) != 0 && has_extra {
            apply_extra(object);
        }
        register_refs(actor);
        if actor != 0 {
            actor_note(actor);
        }
        f.f134 = 0;
        actor_final(actor, 0, 0, 0x7f);
        f.f140 = 0;
        f.f144 = 0x7f;
        clear_list(0);
        f.f124 = 0;
        f.f125 = 0;
        f.f158 = 0;
        f.f15c = 0;
        note_call(0);
        f.f0d8 = 0.0;
        f.f0dc = 0.0;
        f.f135 = 0;
        f.f170 = 1.0;
        f.f058 = 0;
        f.f1da = 0;
        f.f108 = 0;
        f.f168 = 0;
        f.f16c = 0;
        f.f174 = 0.0;
        f.f184 = 0;
        f.f0a4 = 0.0;
        f.f180 = 0;
        f.f0e0 = 0;
        f.f188 = 0;
        f.f189 = 0;
        f.f17c = 0;
        // 17d/17e/17f は f17c の後続バイトとして同じ 0 群。
        f.f068 = 0;
        f.f18a = 0;
        clear_list(1);
        if let Some(node) = tail_list.take() {
            clear_list(2);
            free_node(node);
        }
    }
    f.f248 = 0;
    f.f24c = 0;
    f.f250 = 0;
}

/// VA 00761220 のリスト節点。
#[derive(Clone, Copy)]
pub struct PoolNode {
    pub item: Option<usize>,
    pub next: Option<usize>,
}

/// VA 00761220: パラメータ付きリセット。基底を呼び、フラグ群で前段を行い、
/// フィールド初期化の後、プールへアイテムと節点を順に返却しながらリストを drain し、
/// 条件で仕上げの 2 呼び出しを行う。
#[allow(clippy::too_many_arguments)]
pub fn reset_with_param(
    f: &mut ResetFields,
    nodes: &mut Vec<PoolNode>,
    head: &mut Option<usize>,
    current: &mut Option<usize>,
    param_flags: u32,
    param_object: Option<usize>,
    extra_present: bool,
    cond_b: bool,
    cond_c: bool,
    mut reset_base: impl FnMut(),
    mut call_a: impl FnMut(i32, i32),
    mut call_b: impl FnMut(i32),
    mut call_c: impl FnMut(i32),
    mut call_d: impl FnMut(i32),
    mut sub_call: impl FnMut(),
    mut object_final: impl FnMut(usize, i32, i32, i32),
    mut clear_list: impl FnMut(i32),
    mut extra_call: impl FnMut(),
    mut register_param: impl FnMut(),
    mut item_dispose: impl FnMut(usize),
    mut pool_free: impl FnMut(usize),
    mut node_clear: impl FnMut(usize),
    mut finish_call: impl FnMut(),
    mut object_finish: impl FnMut(usize),
) {
    reset_base();
    if (param_flags & 0x800_0020) != 0 {
        call_a(0, 0);
        call_b(0);
        call_c(0);
        call_d(0);
        f.f16c = 0;
    }
    sub_call();
    if let Some(obj) = param_object {
        object_final(obj, 0, 0, 0x7f);
    }
    f.f140 = 0;
    f.f144 = 0x7f;
    clear_list(0);
    f.f0d8 = 0.0;
    f.f0dc = 0.0;
    f.f124 = 0;
    f.f125 = 0;
    f.f170 = 1.0;
    f.f158 = 0;
    f.f15c = 0;
    f.f135 = 0;
    f.f134 = 0;
    f.f174 = 0.0;
    f.f1da = 0;
    f.f108 = 0;
    f.f168 = 0;
    f.f16c = 0;
    f.f184 = 0;
    f.f180 = 0;
    f.f0e0 = 0;
    f.f188 = 0;
    f.f189 = 0;
    f.f17c = 0;
    f.f068 = 0;
    f.f18a = 0;
    clear_list(1);
    f.f198 = -1.0;
    f.f1a8 = -1;
    f.f234 = 0.0;
    f.f190 = -1;
    f.f244 = -1;
    f.f238 = 0.0;
    f.f23c = 0.0;
    f.f22a = 2;
    f.f22c = 0;
    f.f0e1 = 0;
    f.f19c = 0;
    f.f19d = 0;
    f.f1a4 = 0;
    f.f110 = 0;
    f.f248 = 0;
    f.f24c = 0;
    f.f250 = 0;
    f.f10c = 0;
    f.f194 = 0;
    f.f1c4 = [0.0; 3];
    if cond_b && extra_present {
        extra_call();
    }
    register_param();
    while head.is_some() || current.is_some() {
        let it = *current;
        if let Some(item) = it {
            item_dispose(item);
            pool_free(item);
        }
        let n = *head;
        match n {
            Some(node_idx) => {
                let node = nodes[node_idx];
                *head = node.next;
                *current = node.item;
                nodes[node_idx].next = None;
                node_clear(node_idx);
                pool_free(node_idx);
            }
            None => {
                *current = None;
            }
        }
    }
    finish_call();
    if param_object.is_some() && cond_c {
        object_finish(param_object.unwrap());
    }
}

/// VA 00762170: 検出半径の計算と対象リストの統合・並べ替え。
/// 大域フラグへ引数を書き、対象の種別で半径を決め、範囲呼び出しを行い、
/// 大域リストを自己リストへ統合してから、判定が立つ要素を前へ集める交換ループを回す。
#[allow(clippy::too_many_arguments)]
pub fn detect_and_sort(
    global_flag: &mut bool,
    flag: bool,
    actor: usize,
    actor_cell: i32,
    actor_pos: [f32; 3],
    object: Option<DetectObject>,
    other: Option<(i32, [f32; 3])>,
    global_items: Vec<Option<usize>>,
    own_items: &mut Vec<Option<usize>>,
    mut radius_default: impl FnMut(usize) -> i32,
    mut radius_try: impl FnMut(usize, usize) -> Option<f32>,
    mut object_pos_of: impl FnMut(usize, usize) -> [f32; 3],
    mut range_call: impl FnMut(i32, [f32; 3], f32, [f32; 3], f32, usize),
    mut clear_list: impl FnMut(i32),
    mut item_flag: impl FnMut(usize) -> bool,
) {
    *global_flag = flag;
    let obj = match object {
        None => return,
        Some(o) => o,
    };
    let mut f: f32 = 0.0;
    if obj.ty == 3 {
        if obj.proc_kind == Some(1) && (obj.proc_flags & 1) != 0 {
            f = obj.special_value;
        } else {
            f = radius_default(actor) as f32;
        }
    } else if let Some(v) = radius_try(obj.token, actor) {
        f = v;
    } else if obj.proc_kind == Some(1) && (obj.proc_flags & 1) != 0 {
        f = obj.special_value;
    } else {
        f = obj.fallback_value;
    }
    match other {
        Some((cell, pos)) => {
            range_call(cell, pos, f, pos, f, actor);
        }
        None => {
            range_call(actor_cell, actor_pos, f, object_pos_of(obj.token, actor), f, actor);
        }
    }
    clear_list(0);
    // 大域リストの要素を自己リストの先頭へ 1 件ずつ差し込む（原典の節点操作の結果として
    // 大域側は逆順に並ぶ）。
    let mut merged: Vec<Option<usize>> = Vec::new();
    for item in global_items.iter().take_while(|i| i.is_some()) {
        merged.insert(0, *item);
    }
    merged.extend(own_items.iter().copied());
    *own_items = merged;
    clear_list(1);
    // 交換ループ: 先頭要素と各要素を比べ、判定の組なら入れ替える。
    let n = own_items.len();
    if n == 0 {
        return;
    }
    let mut count = n;
    let mut head_idx = 0usize;
    let mut swapped = true;
    while count > 0 {
        if !swapped {
            break;
        }
        swapped = false;
        let mut m = head_idx;
        while m < n {
            let a = own_items[head_idx];
            let b = own_items[m];
            if let (Some(av), Some(bv)) = (a, b) {
                if !item_flag(av) && item_flag(bv) {
                    own_items[head_idx] = Some(bv);
                    own_items[m] = Some(av);
                    swapped = true;
                }
            }
            m += 1;
        }
        count -= 1;
        head_idx += 1;
    }
}

/// VA 00762170 の対象オブジェクト見え方。
#[derive(Clone, Copy)]
pub struct DetectObject {
    pub token: usize,
    pub ty: i32,
    pub proc_kind: Option<i32>,
    pub proc_flags: u32,
    pub special_value: f32,
    pub fallback_value: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_radius_special() {
        let mut flag = false;
        let mut own = vec![Some(1), Some(2)];
        let obj = DetectObject { token: 5, ty: 3, proc_kind: Some(1), proc_flags: 1, special_value: 42.0, fallback_value: 7.0 };
        let mut radius_seen = 0.0f32;
        detect_and_sort(&mut flag, true, 9, 3, [0.0; 3], Some(obj), None,
            vec![Some(8), None], &mut own,
            |_| 10, |_, _| None, |_, _| [1.0, 2.0, 3.0],
            |_, _, r, _, _, _| radius_seen = r,
            |_| {},
            |i| i == 2);
        assert!(flag);
        assert_eq!(radius_seen, 42.0);
        assert_eq!(own[0], Some(2));
    }
}
