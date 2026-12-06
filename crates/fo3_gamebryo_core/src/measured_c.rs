//! 状態コピー・コンストラクタ・セル判定 (原典アドレスは証拠コメントに記載)。

/// 0x00601080: 状態構造体を原典の代入順序でコピーする。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateCopy {
    pub sub0c: u32, pub sub34: u32, pub sub5c: u32,
    pub unk6c: i32, pub unk68: i32, pub unk74: i32, pub unk78: f32, pub unk7c: i32,
    pub unk70: i32, pub ptr94: usize, pub unk88: i32, pub unk98: i32, pub unk8c: i32, pub unk90: i32,
    pub unk99: u8, pub unk9b: u8, pub unk9c: u8, pub unk9d: u8, pub unk9e: u8, pub unk9f: u8,
    pub unka0: u8, pub unka1: u8, pub unka2: u8, pub unka3: u8, pub unka4: u8, pub unka8: i32, pub unkac: u8,
    pub sub_calls: Vec<&'static str>,
}
pub fn copy_state_00601080(source: &StateCopy, dest: &mut StateCopy) {
    dest.sub_calls.push("sub0c"); dest.sub0c = source.sub0c;
    dest.sub_calls.push("sub34"); dest.sub34 = source.sub34;
    dest.unk6c = source.unk6c;
    dest.unk68 = source.unk68;
    dest.sub_calls.push("sub5c"); dest.sub5c = source.sub5c;
    dest.unk74 = source.unk74;
    let t78 = source.unk78;
    dest.unk7c = source.unk7c;
    dest.unk78 = t78;
    dest.unk70 = source.unk70;
    dest.ptr94 = source.ptr94;
    dest.unk70 = source.unk70;
    dest.unk88 = source.unk88;
    dest.unk98 = source.unk98;
    dest.unk8c = source.unk8c;
    dest.unk90 = source.unk90;
    dest.unk99 = source.unk99;
    dest.unk9b = source.unk9b;
    dest.unk9c = source.unk9c;
    dest.unk9d = source.unk9d;
    dest.unk9e = source.unk9e;
    dest.unk9f = source.unk9f;
    dest.unka0 = source.unka0;
    dest.unka1 = source.unka1;
    dest.unka2 = source.unka2;
    dest.unka3 = source.unka3;
    dest.unka4 = source.unka4;
    dest.unka8 = source.unka8;
    dest.unkac = source.unkac;
}

/// 0x00600de0: 参照・セル・オブジェクトの条件を順に確認してフラグを立てる。
pub struct CellCheck { pub v0: u32, pub has_cell: bool, pub object_field18: Option<i32>, pub check_result: usize }
pub fn cell_flag_00600de0(input: &CellCheck, player: usize, flag: &mut u8) {
    if input.v0 >= 0xE { return; }
    *flag = 0;
    if !input.has_cell { return; }
    let field18 = match input.object_field18 { Some(v) => v, None => return };
    if field18 != 8 { return; }
    if input.check_result != player { return; }
    *flag = 1;
}
