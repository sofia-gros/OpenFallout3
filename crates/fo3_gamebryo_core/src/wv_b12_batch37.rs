//! バッチ37: VA 00771a40（プレイヤーの保存）。

pub type V3 = [f32; 3];

/// VA 00771a40 で書き出すスカラー群。
pub struct PlayerSaveScalars {
    pub block_a: [i32; 73],
    pub block_b: [i32; 73],
    pub block_c: [i32; 73],
    pub single_448: i32,
    pub bytes_1: [u8; 12],
    pub ints_1: [i32; 7],
    pub bytes_2: [u8; 6],
    pub pos_field: i32,
    pub ints_2: [i32; 4],
    pub bytes_3: [u8; 5],
    pub ints_3: [i32; 3],
    pub ints_4: [i32; 3],
    pub byte_1fc: u8,
    pub byte_5ac: u8,
    pub bytes_4: [u8; 7],
    pub ints_5: [i32; 6],
    pub bytes_5: [u8; 3],
    pub ints_6: [i32; 2],
    pub block_d: [i32; 5],
}

impl Default for PlayerSaveScalars {
    fn default() -> Self {
        Self {
            block_a: [0; 73],
            block_b: [0; 73],
            block_c: [0; 73],
            single_448: 0,
            bytes_1: [0; 12],
            ints_1: [0; 7],
            bytes_2: [0; 6],
            pos_field: 0,
            ints_2: [0; 4],
            bytes_3: [0; 5],
            ints_3: [0; 3],
            ints_4: [0; 3],
            byte_1fc: 0,
            byte_5ac: 0,
            bytes_4: [0; 7],
            ints_5: [0; 6],
            bytes_5: [0; 3],
            ints_6: [0; 2],
            block_d: [0; 5],
        }
    }
}

/// リンク項目の見え方。
#[derive(Clone, Copy)]
pub struct LinkItem {
    pub form: usize,
    pub flagged: bool,
}

/// バイト記録の見え方。
#[derive(Clone, Copy)]
pub struct ByteRecord {
    pub form: usize,
    pub first: u8,
    pub second: u8,
}

/// ワード記録の見え方。
#[derive(Clone, Copy)]
pub struct WordRecord {
    pub form: usize,
    pub first: i32,
    pub second: i32,
}

/// 関係記録の見え方。
#[derive(Clone, Copy)]
pub struct RelationRecord {
    pub owner: usize,
    pub relation: u8,
    pub flag: u8,
}

/// 値記録の見え方。
#[derive(Clone, Copy)]
pub struct ValueRecord {
    pub form: usize,
    pub value: i32,
}

/// VA 00771a40: プレイヤーの保存。スカラー群を固定順で書き、参照群を
/// カウント差し戻し付きで書き出す。
#[allow(clippy::too_many_arguments)]
pub fn save_player(
    scalars: &PlayerSaveScalars,
    sub_object: Option<usize>,
    parent_base: Option<usize>,
    parent_fallback: Option<usize>,
    refs_head: [Option<usize>; 6],
    extra_ref: Option<usize>,
    refs_tail: [Option<usize>; 4],
    list_a: Vec<Option<LinkItem>>,
    list_b: Vec<Option<usize>>,
    array_items: Vec<usize>,
    records_a: Vec<Option<ByteRecord>>,
    records_b: Vec<Option<ByteRecord>>,
    records_c: Vec<Option<WordRecord>>,
    relations: Vec<Option<RelationRecord>>,
    values: Vec<Option<ValueRecord>>,
    tail_form: Option<usize>,
    tail_value: i32,
    pair_values: (f32, f32),
    pos: V3,
    version_bit: bool,
    mut write_int: impl FnMut(i32),
    mut write_byte: impl FnMut(u8),
    mut write_vec: impl FnMut(V3),
    mut write_ref: impl FnMut(usize),
    mut write_count: impl FnMut(u32),
    mut mark: impl FnMut() -> u32,
    mut patch_count: impl FnMut(u32, u32),
    mut sub_save: impl FnMut(usize),
    mut sub_save_b: impl FnMut(),
    mut sub_save_c: impl FnMut(usize),
    mut stream_pos: impl FnMut() -> u32,
    mut item_save: impl FnMut(usize),
    mut tail_save: impl FnMut(usize),
) {
    for v in scalars.block_a {
        write_int(v);
    }
    for v in scalars.block_b {
        write_int(v);
    }
    for v in scalars.block_c {
        write_int(v);
    }
    write_int(scalars.single_448);
    sub_save_b();
    if version_bit {
        let m = mark();
        let start = stream_pos();
        if let Some(s) = sub_object {
            sub_save(s);
        }
        let end = stream_pos();
        patch_count(end.wrapping_sub(start), m);
    }
    for (i, b) in scalars.bytes_1.iter().enumerate() {
        let _ = i;
        write_byte(*b);
    }
    for v in scalars.ints_1 {
        write_int(v);
    }
    for b in scalars.bytes_2 {
        write_byte(b);
    }
    write_int(scalars.pos_field);
    write_vec(pos);
    for v in scalars.ints_2 {
        write_int(v);
    }
    for b in scalars.bytes_3 {
        write_byte(b);
    }
    for v in scalars.ints_3 {
        write_int(v);
    }
    for v in scalars.ints_4 {
        write_int(v);
    }
    write_byte(scalars.byte_1fc);
    write_byte(scalars.byte_5ac);
    for b in scalars.bytes_4 {
        write_byte(b);
    }
    for v in scalars.ints_5 {
        write_int(v);
    }
    for b in scalars.bytes_5 {
        write_byte(b);
    }
    for v in scalars.ints_6 {
        write_int(v);
    }
    for v in scalars.block_d {
        write_int(v);
    }
    if let Some(s) = sub_object {
        sub_save_c(s);
    }
    let base = parent_base.or(parent_fallback);
    for r in refs_head {
        if let Some(v) = r {
            write_ref(v);
        } else {
            write_ref(0);
        }
    }
    if let Some(v) = base {
        write_ref(v);
    } else {
        write_ref(0);
    }
    if let Some(v) = extra_ref {
        write_ref(v);
    } else {
        write_ref(0);
    }
    for r in refs_tail {
        if let Some(v) = r {
            write_ref(v);
        } else {
            write_ref(0);
        }
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for item in &list_a {
            if let Some(it) = item {
                if !it.flagged {
                    write_ref(it.form);
                    count += 1;
                }
            }
        }
        patch_count(count, m);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for item in &list_b {
            if let Some(v) = item {
                write_ref(*v);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    write_count(array_items.len() as u32);
    for item in &array_items {
        item_save(*item);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for rec in &records_a {
            if let Some(r) = rec {
                write_ref(r.form);
                write_byte(r.first);
                write_byte(r.second);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for rec in &records_b {
            if let Some(r) = rec {
                write_ref(r.form);
                write_byte(r.first);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for rec in &records_c {
            if let Some(r) = rec {
                write_int(r.first);
                write_int(r.second);
                write_ref(r.form);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for rec in &relations {
            if let Some(r) = rec {
                write_ref(r.owner);
                write_byte(r.relation);
                write_byte(r.flag);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    {
        let mut count: u32 = 0;
        let m = mark();
        for rec in &values {
            if let Some(r) = rec {
                write_ref(r.form);
                write_int(r.value);
                count += 1;
            }
        }
        patch_count(count, m);
    }
    if let Some(t) = tail_form {
        tail_save(t);
    }
    write_int(tail_value);
    write_int(pair_values.0.to_bits() as i32);
    write_int(pair_values.1.to_bits() as i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_scalars_default() {
        let s = PlayerSaveScalars::default();
        assert_eq!(s.block_a.len(), 73);
    }
}
