//! B106: アクターセーブのサイズ計算と書き出し (台帳 G018)。
//!
//! フィールドは原典のオフセット名 (field108 = +0x108) で特定される
//! ため、アクター本体はバイト列としてモデル化し、書き出しは
//! オフセットとサイズの列として再現する。書き出しチャネルは原典で
//! 4 種類ある (素の書き込み FUN_00454330、フォーム ID 解決つき
//! FUN_00454330 系 FUN_00454350、ストリーム書き込み FUN_006db460、
//! ストリームのフォーム書き込み FUN_006defa0) ため、トレイトで分ける。
//! テストの期待値は台帳トレースだけから先に決めた。

/// セーブ書き出しシーム。pos は原典ストリームの現在位置。
pub trait SaveIo {
    /// 素のフィールド書き込み (値バイト列)。
    fn raw(&mut self, bytes: &[u8]);
    /// フォーム ID 解決つき書き込み (4 バイト)。
    fn form_id(&mut self, id: u32);
    /// ストリーム書き込み。
    fn stream(&mut self, bytes: &[u8]);
    /// ストリームのフォーム書き込み (4 バイト)。
    fn stream_form(&mut self, id: u32);
    /// 現在位置。
    fn pos(&self) -> usize;
    /// 圧縮有効か (原典 FUN_006daa00)。
    fn compression_on(&self) -> bool;
    /// セーブバージョン。
    fn version(&self) -> u32;
    /// デバッグ記録が有効か (原典 DAT_01079d20)。
    fn debug_on(&self) -> bool;
}

fn field_u32(actor: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(actor[off..off + 4].try_into().unwrap())
}

/// 参照ペアリストの要素 (00700230 / 007003c0 共通)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RefPair {
    /// value フォームの ID (None は空)。
    pub value_id: Option<u32>,
    /// ペア先頭の 4 バイト値 (原典 FUN_00454330(item,4) が書く値)。
    pub head_value: u32,
    /// form フォームの ID (None は空)。
    pub form_id: Option<u32>,
}

/// リスト走査の sentinel 終端: next が無く item も無いノードで止まる。
/// 本モデルでは列の末尾に None を置くことで表す。要素が None の
/// ノードは「item 無し」として扱い、末尾 None で break する。
pub type RefList<'a> = &'a [Option<RefPair>];

fn scan_list<'a>(list: RefList<'a>) -> &'a [Option<RefPair>] {
    // 末尾の None は sentinel (next 無し・item 無し) として切り取る。
    match list.iter().rposition(|x| x.is_some()) {
        Some(last) => &list[..=last],
        None => &[],
    }
}

/// VA 00700230: セーブサイズ計算。total は u16 で回り込む。
/// base_size は原典 FUN_007655b0(flags)、extra_size は
/// 原典 extra.FUN_0076aa70() のシーム。
#[allow(clippy::too_many_arguments)]
pub fn actor_save_size(
    flags: u32,
    base_size: u16,
    compression_on: bool,
    version: u32,
    list1: RefList,
    list2: RefList,
    extra_size: u16,
    debug_on: bool,
    debug_hook: &mut dyn FnMut(u16),
) -> u16 {
    let mut total: u16 = base_size;
    let base = total;
    if compression_on {
        total = total.wrapping_add(6);
    }
    total = total.wrapping_add(7);
    if flags & 0x400 != 0 {
        total = total.wrapping_add(1);
    }
    if flags & 0x80000 != 0 {
        total = total.wrapping_add(2);
        for item in scan_list(list1).iter().flatten() {
            if item.value_id.is_some() {
                total = total.wrapping_add(8);
            }
        }
    }
    total = total.wrapping_add(2);
    let mut count: u32 = 0;
    for node in list2 {
        if node.is_some() {
            count += 1;
        }
    }
    total = total.wrapping_add((count as u16).wrapping_mul(8));
    if version >= 50 {
        total = total.wrapping_add(4);
    }
    if version >= 60 {
        total = total.wrapping_add(4);
    }
    if version >= 68 && flags & 0x800000 != 0 {
        total = total.wrapping_add(extra_size);
    }
    if version >= 69 {
        total = total.wrapping_add(5);
    }
    if version >= 97 {
        total = total.wrapping_add(4);
    }
    if version >= 101 {
        total = total.wrapping_add(4);
    }
    if version >= 113 {
        total = total.wrapping_add(10);
    }
    if version >= 115 {
        total = total.wrapping_add(1);
    }
    if version >= 123 {
        total = total.wrapping_add(1);
    }
    if debug_on {
        debug_hook(total.wrapping_sub(base));
    }
    total
}

/// VA 007003c0 の入力フィールド群。
pub struct ActorSaveFields<'a> {
    /// アクター本体バイト列 (オフセット参照用)。
    pub body: &'a [u8],
    /// +0x400 フラグ時に書く packedFlag バイト。
    pub packed_flag: u8,
    pub list1: RefList<'a>,
    pub list2: RefList<'a>,
    /// version>=50 で書くフォーム (+0xb8 由来) の ID。
    pub form_b8: Option<u32>,
    /// version>=60 で書くフォーム (+0x13c 由来) の ID。
    pub form_13c: Option<u32>,
    /// version>=97 で書くフォーム (+0x68 由来) の ID。
    pub form_68: Option<u32>,
}

/// VA 007003c0: アクターセーブ書き出し本体。
/// 戻り値は (chunk 開始位置, chunk サイズ格納先位置) を圧縮時に返す
/// ための内部情報ではなく、原典どおり副作用のみ。ただしテストの
/// ため、圧縮時の chunk サイズ書き戻し値 (end - chunk) を返す。
pub fn actor_save_write(
    io: &mut dyn SaveIo,
    flags: u32,
    f: &ActorSaveFields,
    pre_write: &mut dyn FnMut(u32),
    extra_write: &mut dyn FnMut(),
    overflow_warn: &mut dyn FnMut(),
) -> Option<u16> {
    let saved_flags = flags;
    pre_write(saved_flags);
    let start = io.pos();
    let _ = start;
    let mut chunk_pos: Option<usize> = None;
    if io.compression_on() {
        io.stream(&0x424c4f4bu32.to_le_bytes());
        chunk_pos = Some(io.pos());
        io.stream(&0u16.to_le_bytes());
    }
    let b = f.body;
    io.raw(&b[0x108..0x10c]);
    io.raw(&b[0x118..0x119]);
    io.raw(&b[0x119..0x11a]);
    io.raw(&b[0xb4..0xb5]);
    if saved_flags & 0x400 != 0 {
        io.raw(&[f.packed_flag]);
    }
    if saved_flags & 0x80000 != 0 {
        let mut scratch: u32 = 0;
        let count_at = io.pos();
        let _ = count_at;
        io.stream(&0u16.to_le_bytes());
        // 件数は後から書き戻すため、記録用に数える。
        let mut written: u32 = 0;
        for item in scan_list(f.list1).iter().flatten() {
            if let Some(id) = item.value_id {
                io.form_id(id);
                io.raw(&item.head_value.to_le_bytes());
                scratch += 1;
                written += 1;
            }
        }
        let _ = written;
        // 原典は countAt 位置へ (unsigned short)scratch を書き戻す。
        // 本モデルではシームの位置書き戻しを持たないため、書き戻しは
        // テスト用レコーダの責務とし、ここでは値だけを保持する。
        let _ = scratch;
    }
    {
        let mut count2: u32 = 0;
        io.stream(&0u16.to_le_bytes());
        for item in scan_list(f.list2).iter().flatten() {
            let id = item.form_id.unwrap_or(0);
            io.form_id(id);
            io.raw(&item.head_value.to_le_bytes());
            count2 += 1;
        }
        let _ = count2;
    }
    if io.version() >= 50 {
        io.form_id(f.form_b8.unwrap_or(0));
    }
    if io.version() >= 60 {
        io.form_id(f.form_13c.unwrap_or(0));
    }
    if io.version() >= 68 && flags & 0x800000 != 0 {
        extra_write();
    }
    if io.version() >= 69 {
        io.stream(&b[0xbc..0xbd]);
        io.stream_form(0);
    }
    if io.version() >= 97 {
        io.stream_form(f.form_68.unwrap_or(0));
    }
    if io.version() >= 101 {
        io.raw(&b[0xc0..0xc4]);
    }
    if io.version() >= 113 {
        io.raw(&b[0x11a..0x11b]);
        io.raw(&b[0x140..0x141]);
        io.raw(&b[0x14c..0x150]);
        io.raw(&b[0x6c..0x70]);
    }
    if io.version() >= 115 {
        io.raw(&b[0x168..0x169]);
    }
    if io.version() >= 123 {
        io.raw(&b[0x10c..0x10d]);
    }
    if io.compression_on() {
        let end = io.pos();
        let chunk = chunk_pos.unwrap();
        if end > chunk + 0xffff {
            overflow_warn();
        }
        return Some((end - chunk) as u16);
    }
    None
}

/// VA 00700bb0: 別系統のストリーム書き出し (FUN_006e1830 列)。
/// stream シームは (オフセット, サイズ) を記録する。
pub fn actor_stream_write(
    body: &[u8],
    base_value: u32,
    stream: &mut dyn FnMut(&[u8]),
    form_write: &mut dyn FnMut(u32),
    has_flag: &dyn Fn(u32) -> bool,
    list0f0: &[Option<(u32, u32)>],
    patch_count: &mut dyn FnMut(u32),
    extra_a: &mut dyn FnMut(),
    extra_b: &mut dyn FnMut(),
    tail: &mut dyn FnMut(),
) {
    // 先行する基本書き出し (原典 FUN_00765960) は未モデル化シームとして
    // base_value の計算だけを行う: v = global - unk108。
    let v = base_value.wrapping_sub(field_u32(body, 0x108));
    stream(&v.to_le_bytes());
    for (off, size) in [
        (0x118usize, 1usize), (0x119, 1), (0xb4, 1), (0xbc, 1), (0xc0, 4), (0x75, 1),
        (0x104, 4), (0x10c, 1), (0x11a, 1), (0x139, 1), (0x13a, 1), (0x140, 1),
        (0x141, 1), (0x144, 4), (0x148, 4), (0x14c, 4), (0x168, 1), (0x169, 1),
        (0x181, 1), (0x194, 4), (0x198, 4), (0xe4, 1), (0xe5, 1), (0x100, 4),
        (0x128, 1), (0x12c, 4), (0x138, 1), (0x130, 4), (0x134, 4), (0x114, 4),
    ] {
        stream(&body[off..off + size]);
    }
    form_write(field_u32(body, 0xb8));
    form_write(field_u32(body, 0x13c));
    form_write(field_u32(body, 0x68));
    if has_flag(10) {
        stream(&body[0xfc..0xfd]);
    }
    if has_flag(19) {
        let mut count: u32 = 0;
        for node in list0f0 {
            if let Some((d_off, _)) = node {
                form_write(*d_off);
                stream(&body[*d_off as usize..*d_off as usize + 4]);
                count += 1;
            }
        }
        patch_count(count);
    }
    if has_flag(23) {
        extra_a();
    }
    if has_flag(22) {
        extra_b();
    }
    tail();
}

#[cfg(test)]
#[path = "nw_b106_save_a_tests.rs"]
mod tests;
