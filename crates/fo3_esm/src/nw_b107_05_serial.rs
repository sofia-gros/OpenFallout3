//! 直列化・保存・読み込み系の行。

#[derive(Debug, PartialEq)]
pub struct SerialOwner { pub first_id: u32, pub second_id: u32, pub first_ptr: Option<u32>, pub second_ptr: Option<u32>, pub unk00: u32, pub unk0c: u32, pub tag: u32 }
/// 004018f0: ポインタから ID を確定 (無ければ 0)。ビッグエンディアンフラグ時は
/// 全ワードをバイト交換してから書き出しシーム、書き出し後にもう一度交換して戻す。
/// 最後にポインタ 2 件を復元する。
pub fn r004018f0_serial_save(o: &mut SerialOwner, big_endian: bool, write: &mut dyn FnMut(u32, [u32; 4])) {
    let first = o.first_ptr;
    o.first_id = first.unwrap_or(0);
    let second = o.second_ptr;
    o.second_id = second.unwrap_or(0);
    let swap = |o: &mut SerialOwner| {
        o.unk00 = o.unk00.swap_bytes();
        o.first_id = o.first_id.swap_bytes();
        o.unk0c = o.unk0c.swap_bytes();
        o.second_id = o.second_id.swap_bytes();
    };
    if big_endian { swap(o); }
    let words = [o.unk00, o.first_id, o.unk0c, o.second_id];
    write(o.tag, words);
    if big_endian { swap(o); }
    o.first_ptr = first;
    o.second_ptr = second;
}

/// 00405790: フラグ時は unk1c/unk20/unk24 を交換してから 0x10 バイト書き出し、
/// 書き出し後に p[0..3] を再交換する。
pub fn r00405790_serial_save(fields: &mut [u32; 3], big_endian: bool, tag: u32, write: &mut dyn FnMut(u32, [u32; 3])) {
    if big_endian { for f in fields.iter_mut() { *f = f.swap_bytes(); } }
    write(tag, *fields);
    if big_endian { for f in fields.iter_mut() { *f = f.swap_bytes(); } }
}

/// 00409130: フォームなし & scale==1.0 なら何もしない。
/// record = { id: フォームID or 0, value: 種別42で値ありなら値のID、それ以外は (unsigned)value, scale }。
/// ビッグエンディアン時は id/value/scale をバイト交換。タグ 0x44454f43 で 12 バイト書き出し。
pub fn r00409130_save_record(
    form: Option<(u32, u8)>, value_id: u32, scale: f32, big_endian: bool,
    write: &mut dyn FnMut([u32; 3]),
) {
    if form.is_none() && scale == 1.0 { return; }
    let (mut id, mut value) = match form {
        Some((fid, ty)) => (fid, if ty == 42 && value_id != 0 { value_id } else { value_id }),
        None => (0, 0),
    };
    let mut scale_bits = scale.to_bits();
    if big_endian {
        id = id.swap_bytes();
        value = value.swap_bytes();
        scale_bits = scale_bits.swap_bytes();
    }
    write([id, value, scale_bits]);
}

/// 00408e50: source がなければ false。種別が 0x44454f43 でなければ false。
/// 12 バイト読み、source のバイト 0x299 が false と異なれば (=真なら) 3 ワードを交換。
/// unk00/unk04 へ int、unk08 へ float として代入し true。
pub fn r00408e50_load(source: Option<(u32, [u32; 3], u8)>) -> (bool, i32, i32, f32) {
    let mut result = (false, 0, 0, 0.0f32);
    if let Some((kind, mut buf, flag_byte)) = source {
        if kind == 0x44454f43 {
            if flag_byte != 0 { for w in buf.iter_mut() { *w = w.swap_bytes(); } }
            result = (true, buf[0] as i32, buf[1] as i32, f32::from_bits(buf[2]));
        }
    }
    result
}

/// 004012d0 (部分): チャンクレコード受信。タグ分岐の本体はシーム。
/// 対象タグ集合: 0x44444f4d, 0x4c444f4d, 0x54444f4d, 0x44534f4d ほか。
pub fn r004012d0_receive(tag: i32, seam: &mut dyn FnMut(i32)) { seam(tag); }
/// 00401ff0 (部分): 効果レコード処理の本体はシーム。
pub fn r00401ff0_effect_record(seam: &mut dyn FnMut()) { seam(); }
/// 00405ab0 (部分): レコードファイル読み取りのタグ分岐本体はシーム。
pub fn r00405ab0_read_record(tag: i32, seam: &mut dyn FnMut(i32)) { seam(tag); }
/// 004125c0 (部分): 追加データリスト保存の本体はシーム。
pub fn r004125c0_save_list(flags: u32, seam: &mut dyn FnMut(u32)) { seam(flags); }
/// 00412920 (部分): 保存シェルの本体はシーム。
pub fn r00412920_save_shell(flags: u32, seam: &mut dyn FnMut(u32)) { seam(flags); }
/// 00415080 (部分): ストリーム保存の本体はシーム。
pub fn r00415080_save_stream(seam: &mut dyn FnMut()) { seam(); }
/// 00419d30 (部分): 修正リスト読み取りの本体はシーム。
pub fn r00419d30_fixup_load(seam: &mut dyn FnMut()) { seam(); }
/// 0041a300 (部分): バッファ読み取りの本体はシーム。
pub fn r0041a300_load_buffer(seam: &mut dyn FnMut()) { seam(); }
/// 0041b640 (部分): ファイルからの追加データ読み取り (エンディアン処理含む) の本体はシーム。
pub fn r0041b640_load_file(seam: &mut dyn FnMut()) { seam(); }
/// 00417a10 (部分): 追加データローダの巨大分岐本体はシーム。
pub fn r00417a10_load_extra(seam: &mut dyn FnMut()) { seam(); }
