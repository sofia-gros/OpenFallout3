//! バッチ14: リスト走査、経路登録、発声、保存書き込み。

/// VA 00772520: 保持者があればそのリストを辿り、各要素へ適用する（空要素で停止）。
pub fn visit_all_items(
    holder: Option<usize>,
    items: &[Option<usize>],
    mut apply: impl FnMut(usize),
) {
    if holder.is_some() {
        for item in items {
            match item {
                None => break,
                Some(it) => apply(*it),
            }
        }
    }
}

/// VA 00772750: 移動アニメーション経路の登録。大域経路と自己経路のそれぞれについて、
/// 最後の区切り位置へ接尾辞を差し替えて登録を繰り返す。
/// 2 つ目の経路で区切りが無い場合は原典では未定義動作（対象外）。
pub fn register_locomotion_paths(
    global_path: &str,
    own_path: &str,
    mut register: impl FnMut(&str, i32, i32),
) {
    let mut path = global_path.to_string();
    if let Some(sep) = path.rfind('\\') {
        path.truncate(sep + 1);
        path.push_str("IdleAnims");
    }
    register(&path, 0, 0);
    let sep = path.rfind('\\').unwrap();
    for suffix in [
        "\\Locomotion\\IdleAnims",
        "\\Locomotion\\Hurt\\IdleAnims",
        "\\Locomotion\\Male\\IdleAnims",
        "\\Locomotion\\Female\\IdleAnims",
        "\\Locomotion\\Toddler\\IdleAnims",
    ] {
        path.truncate(sep);
        path.push_str(suffix);
        register(&path, 0, 0);
    }
    let mut path = own_path.to_string();
    let sep = path.rfind('\\').unwrap();
    for suffix in [
        "\\Locomotion\\IdleAnims",
        "\\Locomotion\\Hurt\\IdleAnims",
        "\\Locomotion\\Male\\IdleAnims",
        "\\Locomotion\\Female\\IdleAnims",
        "\\Locomotion\\Child\\IdleAnims",
    ] {
        path.truncate(sep);
        path.push_str(suffix);
        register(&path, 0, 0);
    }
}

/// VA 007729e0: 発声。値が非正でフラグがあれば内部スロットから値を取り直し、
/// それでも非正ならフラグを落とす。2 つの対象へ同じ引数で再生し、
/// サブへは（フラグ, 元の値）で、UI があれば元のフラグで通知する。
pub fn play_voice(
    field_target: Option<usize>,
    b: bool,
    f: f32,
    inner: Option<usize>,
    self_is_tls: bool,
    tls_target: Option<usize>,
    inner_target: Option<usize>,
    ui: Option<usize>,
    mut slot_value: impl FnMut(usize) -> f32,
    mut play: impl FnMut(Option<usize>, bool, f32, i32, f32, i32),
    mut sub_call: impl FnMut(bool, f32),
    mut ui_call: impl FnMut(usize, bool),
) {
    let mut v = f;
    if b && v <= 0.0 {
        if let Some(o) = inner {
            v = slot_value(o);
        }
    }
    let mut b2 = b;
    if b && v <= 0.0 {
        b2 = false;
    }
    play(field_target, b2, v, 0, 0.0, 1);
    let p = if self_is_tls { tls_target } else { inner_target };
    play(p, b2, v, 0, 0.0, 1);
    sub_call(b2, f);
    if let Some(u) = ui {
        ui_call(u, b);
    }
}

/// VA 00772ae0: 値の伝播。先に自己側の呼び出しを行い、サブがあれば同じ値を渡す。
pub fn propagate_value(value: f32, sub: Option<usize>, mut first: impl FnMut(f32), mut second: impl FnMut(usize, f32)) {
    first(value);
    if let Some(p) = sub {
        second(p, value);
    }
}

// ---- VA 00770d90: 保存書き込み ----
// 書き込み先フィールドの識別子（出現順）。
pub const F_BLOCK_A: u32 = 1;
pub const F_BLOCK_B: u32 = 2;
pub const F_BLOCK_C: u32 = 3;
pub const F_SCALAR: u32 = 4;

/// VA 00770d90 で使うリスト節点。
#[derive(Clone, Copy)]
pub struct SaveListNode {
    pub empty: bool,
    pub id: Option<u32>,
}

/// VA 00770d90 の効果節点。
pub struct SaveEffectNode {
    pub owner_id: u32,
    pub value: u8,
    /// (一致するか, リンク値)
    pub links: Vec<(bool, u8)>,
}

/// VA 00770d90 の入力。
pub struct SaveWriteInput {
    pub flags: u32,
    pub version: u32,
    pub stream_active: bool,
    pub debug: bool,
    pub entry: Option<(u32, i32, String)>,
    pub has_process: bool,
    pub count_field: u32,
    pub form_ids: [Option<u32>; 9],
    pub id_old_block: Option<u32>,
    pub id_v40: Option<u32>,
    pub id_v42: Option<u32>,
    pub id_v57: Option<u32>,
    pub id_v60: Option<u32>,
    pub id_v6c_nested: Option<u32>,
    pub map_entries: Option<Vec<(u32, u8)>>,
    pub global_list: Vec<SaveListNode>,
    pub own_list: Vec<SaveListNode>,
    pub effects: Vec<SaveEffectNode>,
    pub mods: Vec<(u32, u32)>,
    pub form_after_lists: Option<u32>,
    pub full_name: String,
    pub cell_id: Option<u32>,
    pub cell_is_default: bool,
    pub form_final: Option<u32>,
    pub state_flag: u8,
    pub global_value: u32,
}

/// VA 00770d90: 保存データの書き込み。2 つのブロック枠（有効な場合にタグと長さの
/// 後付け）を持ち、版数で分岐しながらフィールド・フォーム ID・リストを順に書く。
/// カーソルは全書き込みで進むものとして追跡する。
#[allow(clippy::too_many_arguments)]
pub fn write_save_data(
    input: &SaveWriteInput,
    cursor: &mut usize,
    mut write_stream: impl FnMut(&[u8]),
    mut write_raw: impl FnMut(u32, u32),
    mut write_ref: impl FnMut(u32),
    mut write_named: impl FnMut(&str, u32),
    mut patch_length: impl FnMut(usize, u16),
    mut error: impl FnMut(&str, &str, i32),
    mut save_sub: impl FnMut(u32) -> usize,
    mut save_extra: impl FnMut() -> usize,
    mut save_mid_first: impl FnMut() -> usize,
    mut save_mid_second: impl FnMut() -> usize,
    mut save_base: impl FnMut() -> usize,
    mut save_cell: impl FnMut() -> usize,
    mut log: impl FnMut(String),
) {
    let start = *cursor;
    let mut first_length_pos: Option<usize> = None;
    if input.stream_active {
        let tag: u32 = 0x424c_4f4b;
        write_stream(&tag.to_le_bytes());
        *cursor += 4;
        first_length_pos = Some(*cursor);
        write_stream(&0u16.to_le_bytes());
        *cursor += 2;
    }
    let raw = |cursor: &mut usize, write_raw: &mut dyn FnMut(u32, u32), size: u32| {
        write_raw(F_BLOCK_A, size);
        *cursor += size as usize;
    };
    raw(cursor, &mut write_raw, 0x124);
    raw(cursor, &mut write_raw, 0x124);
    if input.version >= 0x31 {
        raw(cursor, &mut write_raw, 0x124);
    }
    raw(cursor, &mut write_raw, 4);
    if input.debug {
        if let Some((id, value, ref name)) = input.entry {
            log(format!(
                "Save(): {} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                *cursor - start, id, name, value, 0x2cc8, "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp"
            ));
        }
    }
    if input.stream_active {
        let pos = first_length_pos.unwrap();
        if *cursor > pos + 0xffff {
            error("Save block too large", "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp", 0x2cc8);
        }
        patch_length(pos, (*cursor - pos) as u16);
    }
    *cursor += save_sub(input.flags);
    let second_start = *cursor;
    let mut second_length_pos: Option<usize> = None;
    if input.stream_active {
        let tag: u32 = 0x424c_4f4b;
        write_stream(&tag.to_le_bytes());
        *cursor += 4;
        second_length_pos = Some(*cursor);
        write_stream(&0u16.to_le_bytes());
        *cursor += 2;
    }
    if input.flags & 0x1000_0000 != 0 {
        *cursor += save_extra();
    }
    // 位置はプロセスの保存フックか大域既定値から取る（値そのものは書き込み時に使う）。
    let _position_from_process = input.has_process;
    for size in [1u32, 1, 1, 1, 4, 4, 4, 4, 1, 1, 4, 4, 1, 4, 1, 4, 12, 4, 4, 4] {
        raw(cursor, &mut write_raw, size);
    }
    write_stream(&[0; 4]);
    *cursor += 4;
    for size in [1u32, 4, 1, 1, 4, 4, 1] {
        raw(cursor, &mut write_raw, size);
    }
    if (0x28..0x2d).contains(&input.version) {
        raw(cursor, &mut write_raw, 12);
        raw(cursor, &mut write_raw, 12);
    }
    if input.version >= 0x39 {
        raw(cursor, &mut write_raw, 0x68);
        raw(cursor, &mut write_raw, 0x14);
    }
    if input.version >= 0x3f {
        raw(cursor, &mut write_raw, 1);
    }
    if input.version >= 0x40 {
        write_stream(&[0; 4]);
        *cursor += 4;
        raw(cursor, &mut write_raw, 4);
        raw(cursor, &mut write_raw, 4);
    }
    if input.version >= 0x49 {
        raw(cursor, &mut write_raw, 4);
        raw(cursor, &mut write_raw, 1);
    }
    if input.version >= 0x71 {
        raw(cursor, &mut write_raw, 1);
        raw(cursor, &mut write_raw, 1);
        raw(cursor, &mut write_raw, 4);
        write_ref(input.global_value);
        *cursor += 4;
    }
    if input.version >= 0x78 {
        raw(cursor, &mut write_raw, 1);
    }
    if input.version >= 0x7a {
        raw(cursor, &mut write_raw, 4);
    }
    let mut refr = |cursor: &mut usize, write_ref: &mut dyn FnMut(u32), id: Option<u32>| {
        write_ref(id.unwrap_or(0));
        *cursor += 4;
    };
    for id in input.form_ids {
        refr(cursor, &mut write_ref, id);
    }
    if (0x28..0x2d).contains(&input.version) {
        refr(cursor, &mut write_ref, input.id_old_block);
    }
    if input.version >= 0x40 {
        refr(cursor, &mut write_ref, input.id_v40);
    }
    if input.version >= 0x42 {
        refr(cursor, &mut write_ref, input.id_v42);
    }
    if input.version >= 0x57 {
        refr(cursor, &mut write_ref, input.id_v57);
    }
    if input.version >= 0x60 {
        refr(cursor, &mut write_ref, input.id_v60);
    }
    if input.version >= 0x63 {
        raw(cursor, &mut write_raw, 2);
        // 書き込んだ 2 バイトは値 0 のまま（原典は書き込み後に同じ 0 を上書きする）。
    }
    if input.version >= 0x6c {
        refr(cursor, &mut write_ref, input.id_v6c_nested);
    }
    if input.version >= 0x6f {
        raw(cursor, &mut write_raw, 2);
        if let Some(entries) = &input.map_entries {
            for (id, state) in entries {
                refr(cursor, &mut write_ref, Some(*id));
                raw(cursor, &mut write_raw, 1);
                let _ = state;
            }
        }
    }
    if input.version >= 0x73 {
        let count_pos = *cursor;
        raw(cursor, &mut write_raw, 2);
        let mut count: u32 = 0;
        for node in &input.global_list {
            if node.empty {
                break;
            }
            refr(cursor, &mut write_ref, node.id);
            count += 1;
        }
        patch_length(count_pos, count as u16);
    }
    // 中間サブ保存（2 件）。
    *cursor += save_mid_first();
    *cursor += save_mid_second();
    refr(cursor, &mut write_ref, input.form_after_lists);
    {
        let count_pos = *cursor;
        raw(cursor, &mut write_raw, 2);
        let mut count: u32 = 0;
        for node in &input.own_list {
            if node.empty {
                break;
            }
            refr(cursor, &mut write_ref, node.id);
            count += 1;
        }
        patch_length(count_pos, count as u16);
    }
    {
        let count_pos = *cursor;
        raw(cursor, &mut write_raw, 2);
        let mut count: u32 = 0;
        for e in &input.effects {
            refr(cursor, &mut write_ref, Some(e.owner_id));
            let mut found: u8 = 0;
            for (matches, value) in &e.links {
                if *matches {
                    found = *value;
                    break;
                }
            }
            raw(cursor, &mut write_raw, 1);
            let _ = found;
            raw(cursor, &mut write_raw, 1);
            count += 1;
        }
        patch_length(count_pos, count as u16);
    }
    {
        let count_pos = *cursor;
        raw(cursor, &mut write_raw, 2);
        let mut count: u32 = 0;
        for (form_id, _value) in &input.mods {
            refr(cursor, &mut write_ref, Some(*form_id));
            raw(cursor, &mut write_raw, 4);
            count += 1;
        }
        patch_length(count_pos, count as u16);
    }
    *cursor += save_base();
    {
        let len = (input.full_name.len() + 1) as u8;
        raw(cursor, &mut write_raw, 1);
        write_named(&input.full_name, len as u32);
        *cursor += len as usize;
    }
    if input.version >= 0x2c {
        refr(cursor, &mut write_ref, input.cell_id);
        if input.cell_id.is_some() && input.cell_is_default {
            *cursor += save_cell();
        }
    }
    if input.version >= 0x45 {
        refr(cursor, &mut write_ref, input.form_final);
    }
    if input.debug {
        if let Some((id, value, ref name)) = input.entry {
            log(format!(
                "Save(): {} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                *cursor - second_start, id, name, value, 0x2eae, "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp"
            ));
        }
    }
    if input.stream_active {
        let pos = second_length_pos.unwrap();
        if *cursor > pos + 0xffff {
            error("Save block too large", "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\AI\\PlayerCharacter.cpp", 0x2eae);
        }
        patch_length(pos, (*cursor - pos) as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn locomotion_paths() {
        let got = RefCell::new(Vec::new());
        register_locomotion_paths("a\\b\\c", "x\\y", |p, _, _| got.borrow_mut().push(p.to_string()));
        let g = got.borrow();
        assert_eq!(g.len(), 11);
        assert_eq!(g[0], "a\\b\\IdleAnims");
        assert_eq!(g[1], "a\\b\\Locomotion\\IdleAnims");
        assert_eq!(g[6], "x\\Locomotion\\IdleAnims");
    }

    #[test]
    fn voice_logic() {
        let log = RefCell::new(Vec::new());
        play_voice(Some(1), true, 0.0, Some(2), false, None, Some(3), None,
            |_| -5.0,
            |t, b, v, _, _, _| log.borrow_mut().push((t, b, v)),
            |_, _| {},
            |_, _| {});
        let l = log.borrow();
        assert_eq!(l[0], (Some(1), false, -5.0));
        assert_eq!(l[1], (Some(3), false, -5.0));
    }
}
