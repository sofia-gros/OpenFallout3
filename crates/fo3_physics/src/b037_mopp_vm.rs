//! B037 下書き: MOPP バイトコード仮想機械群。
//!
//! 全件検索 VM（再帰下降）、形状クエリ VM（DOP 分割シーム付き）、
//! ヒットエントリ追加、状態リセット、ソルバ初期化、配列クリアを扱う。

/// MOPP クエリ（オフセット 3 成分 + インデックス + プロパティ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoppQuery {
    /// 整数オフセット 3 成分。
    pub offset: [i32; 3],
    /// インデックス（シフト量の基準）。
    pub index: i32,
    /// プロパティ 4 件。
    pub properties: [u32; 4],
    /// プロパティ件数（プリミティブ ID への加算にも使われる）。
    pub property_count: u32,
}

/// MOPP 状態（プリミティブオフセット + プロパティ）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoppState {
    /// プリミティブオフセット。
    pub primitive_offset: u32,
    /// プロパティ 4 件。
    pub properties: [u32; 4],
}

/// VM の実行結果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmOutcome {
    /// 正常終了。
    Done,
    /// 未知コマンド（データ破損として報告される経路）。
    UnknownCommand(u8),
}

/// 全件検索 VM: バイトコードを解釈し、到達したプリミティブ ID を集める。
/// 分割コマンドは左右双方へ再帰する。0x53 のデコード済み ID 取得はシーム。
pub fn find_all(
    state: &MoppState,
    code: &[u8],
    results: &mut Vec<u32>,
    decode_id: &dyn Fn(&[u8]) -> u32,
) -> VmOutcome {
    let mut state = *state;
    let mut pc = 0usize;
    loop {
        let command = code[pc];
        match command {
            0x10..=0x1c => {
                let second_offset = code[pc + 3] as usize;
                pc += 4;
                if find_all(&state, &code[pc..], results, decode_id) == VmOutcome::Done {}
                pc += second_offset;
            }
            0x20..=0x22 => {
                let second_offset = code[pc + 2] as usize;
                pc += 3;
                find_all(&state, &code[pc..], results, decode_id);
                pc += second_offset;
            }
            0x23..=0x25 => {
                let first_offset = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                let second_offset = ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize;
                pc += 7;
                find_all(&state, &code[pc + first_offset..], results, decode_id);
                pc += second_offset;
            }
            0x29..=0x2b | 0x26..=0x28 => {
                pc += if command >= 0x29 { 7 } else { 3 };
            }
            5 => pc += code[pc + 1] as usize + 2,
            6 => pc += ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize + 3,
            7 => {
                pc += (((code[pc + 1] as usize) << 8) + code[pc + 2] as usize) * 256
                    + code[pc + 3] as usize
                    + 4
            }
            1..=4 => pc += 4,
            9 => {
                let offset = code[pc + 1] as u32;
                state.primitive_offset += offset;
                pc += 2;
            }
            10 => {
                let offset = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                state.primitive_offset += offset;
                pc += 3;
            }
            11 => {
                let offset = ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                    | code[pc + 3] as u32)
                    << 8
                    | code[pc + 4] as u32;
                state.primitive_offset = offset;
                pc += 5;
            }
            0x60..=0x63 => {
                state.properties[(command - 0x60) as usize] = code[pc + 1] as u32;
                pc += 2;
            }
            0x64..=0x67 => {
                state.properties[(command - 0x64) as usize] =
                    ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                pc += 3;
            }
            0x68..=0x6b => {
                state.properties[(command - 0x68) as usize] =
                    ((((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8
                        | code[pc + 3] as u32)
                        << 8
                        | code[pc + 4] as u32;
                pc += 5;
            }
            0x50 => append_primitive(results, &state, code[pc + 1] as u32, &mut pc, 2),
            0x51 => append_primitive(
                results,
                &state,
                ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32,
                &mut pc,
                3,
            ),
            0x52 => append_primitive(
                results,
                &state,
                (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) * 256 + code[pc + 3] as u32,
                &mut pc,
                4,
            ),
            0x53 => {
                let id = decode_id(&code[pc..]);
                append_primitive(results, &state, id, &mut pc, 1);
            }
            0x30..=0x4f => append_primitive(results, &state, (command - 0x30) as u32, &mut pc, 1),
            _ => return VmOutcome::UnknownCommand(command),
        }
        if pc >= code.len() {
            return VmOutcome::Done;
        }
    }
}

fn append_primitive(results: &mut Vec<u32>, state: &MoppState, id: u32, pc: &mut usize, len: usize) {
    results.push(id + state.primitive_offset);
    *pc += len;
}

/// ヒットエントリ（カーソル追加用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HitEntry {
    /// フラグ値。
    pub flag_value: u32,
    /// フラグがある場合に格納される補助値。
    pub aux: i32,
    /// 共有フラグ。
    pub shared_flag: u32,
    /// 現在データへの参照識別子。
    pub data: usize,
}

/// エントリ追加: フラグ値・補助値・共有フラグ・現在データを書き、カーソルを進める。
pub fn append_hit_entry(
    entries: &mut Vec<HitEntry>,
    flag_value: u32,
    aux: i32,
    shared_flag: u32,
    current: usize,
) {
    let mut entry = HitEntry { flag_value, ..Default::default() };
    if flag_value != 0 {
        entry.aux = aux;
        entry.shared_flag = shared_flag;
        entry.data = current;
    }
    entries.push(entry);
}

/// ヒットリストへの追加（重複時は追加しない）。
/// 戻り値: (追加されたか, 選択状態が立ったか)。
pub fn add_hit_if_absent(
    list: &mut Vec<usize>,
    item: usize,
    flag_b8: bool,
    selected_item: usize,
    has_selection: &mut bool,
    stand_in_append: &mut dyn FnMut(usize),
) -> bool {
    if list.contains(&item) {
        return false;
    }
    let selected = flag_b8 && item == selected_item;
    if !flag_b8 || selected {
        stand_in_append(item);
    }
    let result = *has_selection || selected;
    *has_selection = result;
    list.push(item);
    if *has_selection {
        return true;
    }
    false
}

/// VM 状態リセット値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VmResetState {
    /// +0x34（0）。
    pub field_34: u32,
    /// +0x38（0）。
    pub field_38: u32,
    /// +0x3c（0x80000000）。
    pub field_3c: u32,
    /// +0xb0（0）。
    pub field_b0: i32,
    /// +0xb4（-1）。
    pub field_b4: i32,
    /// +0xb8（0）。
    pub field_b8: i32,
    /// +0xbc（0）。
    pub field_bc: i32,
}

/// 状態リセットの既定値を返す。
pub fn vm_reset_state() -> VmResetState {
    VmResetState {
        field_34: 0,
        field_38: 0,
        field_3c: 0x8000_0000,
        field_b0: 0,
        field_b4: -1,
        field_b8: 0,
        field_bc: 0,
    }
}

/// hk 配列のクリア: 件数を 0 にし、外部確保の場合のみ解放シームを呼ぶ。
pub fn clear_array(
    data: &mut Option<Vec<u32>>,
    flags: &mut u32,
    count: &mut usize,
    free: &mut dyn FnMut(usize),
) {
    let u_flags = *flags;
    *count = 0;
    if u_flags & 0x8000_0000 == 0 {
        let capacity = (u_flags & 0x3fff_ffff) as usize;
        free(capacity * 4);
    }
    *data = None;
    *flags = 0x8000_0000;
}

/// ソルバ初期化の中核計算結果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolverInit {
    /// 逆質量（入力ベクトル第 4 成分の逆数）。
    pub inverse_mass: f32,
    /// コピーされた入力ベクトル。
    pub vector: [f32; 4],
    /// 範囲の下限（13 件すべて同値）。
    pub range_min: f32,
    /// 範囲の上限（13 件すべて同値）。
    pub range_max: f32,
}

/// ソルバ初期化: 逆質量と範囲を求める。
/// `scale_constant` は共有倍精度定数、`range_constant` は範囲係数（共にシーム）。
pub fn solver_init(input_vector: [f32; 4], scale_constant: f64, range_constant: f64) -> SolverInit {
    let inverse_mass = 1.0 / input_vector[3];
    let t = (inverse_mass as f64 * scale_constant) as f32;
    SolverInit {
        inverse_mass,
        vector: input_vector,
        range_min: (-(t as f64) * range_constant) as f32,
        range_max: (t as f64 * range_constant) as f32,
    }
}

/// ソルバへの委譲シーム（3 引数をそのまま渡す）。
pub trait SolverSeam {
    /// ソルバで解く。
    fn solve(&mut self, a: usize, b: usize, c: usize);
}

/// 委譲ラッパ: ソルバを生成済みとして 3 引数を渡す。
pub fn solve_with_solver<S: SolverSeam>(solver: &mut S, a: usize, b: usize, c: usize) {
    solver.solve(a, b, c);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_all_primitives() {
        let state = MoppState::default();
        // op 9 (+offset 5), op 0x50 id=7, op 0x32 (id 2)
        let code = [9u8, 5, 0x50, 7, 0x32];
        let mut results = vec![];
        let out = find_all(&state, &code, &mut results, &|_| 0);
        assert_eq!(out, VmOutcome::Done);
        assert_eq!(results, vec![12, 7]);
    }

    #[test]
    fn find_all_unknown() {
        let state = MoppState::default();
        let mut results = vec![];
        assert_eq!(
            find_all(&state, &[0xff], &mut results, &|_| 0),
            VmOutcome::UnknownCommand(0xff)
        );
    }

    #[test]
    fn reset_and_clear() {
        assert_eq!(vm_reset_state().field_3c, 0x8000_0000);
        assert_eq!(vm_reset_state().field_b4, -1);
        let mut data = Some(vec![1u32]);
        let mut flags = 3u32;
        let mut count = 1usize;
        let mut freed = 0usize;
        clear_array(&mut data, &mut flags, &mut count, &mut |n| freed = n);
        assert_eq!(freed, 12);
        assert_eq!(flags, 0x8000_0000);
    }

    #[test]
    fn solver_init_literals() {
        let s = solver_init([1.0, 2.0, 3.0, 4.0], 2.0, 10.0);
        assert_eq!(s.inverse_mass, 0.25);
        assert_eq!(s.range_max, 5.0);
        assert_eq!(s.range_min, -5.0);
    }

    #[test]
    fn hit_entry_flag() {
        let mut entries = vec![];
        append_hit_entry(&mut entries, 0, 9, 8, 7);
        assert_eq!(entries[0].data, 0);
        append_hit_entry(&mut entries, 1, 9, 8, 7);
        assert_eq!(entries[1], HitEntry { flag_value: 1, aux: 9, shared_flag: 8, data: 7 });
    }
}
