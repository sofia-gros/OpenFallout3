//! 50–99行帯その1: 保存／読込のストリーム列。
//! 未同定の呼び先・大域値は seam（引数・クロージャ）として受け取る。
//! ストリーム読み書きはイベント文字列で観測する。

/// 0x006b4a60: 基底保存の後、flag28(1), unk34(4), unk60(4), unk64(4), flag4c(1) を書き、
/// form2c, form30 をフォーム書出しで書く。
pub fn save_effect_extra(
    _flag28: u8, _unk34: u32, _unk60: u32, _unk64: u32, _flag4c: u8,
    form2c: i32, form30: i32, mut ev: impl FnMut(&str),
) {
    ev("base");
    ev("w:flag28:1");
    ev("w:unk34:4");
    ev("w:unk60:4");
    ev("w:unk64:4");
    ev("w:flag4c:1");
    ev(&format!("wf:{}", form2c));
    ev(&format!("wf:{}", form30));
}

/// 0x006b4ae0: 基底読込の後、flag28(1), unk34(4) を読み、版>=8 で unk60/unk64(各4)、
/// flag4c(1) を読み、2つのフォーム参照を順に解決する。
pub fn load_effect_extra(
    version: u8, mut ev: impl FnMut(&str), resolve: impl Fn(i32) -> i32,
) -> (i32, i32) {
    ev("base");
    ev("r:flag28:1");
    ev("r:unk34:4");
    if version >= 8 {
        ev("r:unk60:4");
        ev("r:unk64:4");
    }
    ev("r:flag4c:1");
    ev("resolve");
    let first = resolve(0);
    ev("resolve");
    let second = resolve(1);
    (first, second)
}

/// 0x006ba1a0: 基底読込の後、hasLocals(1) を読む。真なら locals が無ければ生成し、
/// locals があればそこへ、無ければ一時オブジェクトへ読み込む。
pub fn load_script_locals(has_locals: u8, mut has_stored: bool, mut ev: impl FnMut(&str)) {
    ev("base");
    ev("r:has:1");
    if has_locals != 0 {
        if !has_stored {
            ev("create");
            has_stored = true;
        }
        if has_stored {
            ev("load");
        } else {
            ev("load:temp");
        }
    }
}

/// 0x006b2620: フォームID(4) を専用書出しで書き、名前長(1)、名前バイト列を書き、
/// 最後に登録呼び出し (0, form) を行う。
pub fn save_form_name(form_id: u32, name: &str, mut ev: impl FnMut(&str)) {
    ev(&format!("wid:{}", form_id));
    ev(&format!("wlen:{}", name.len()));
    ev(&format!("wname:{}", name));
    ev("reg:0");
}

/// 0x006a11b0: 版>=0x2a でサイズ(2) を読む（既定 0x1c）。ID と index を読み、
/// フォームとアイテムがそろえば構築して v08(arg) を呼び結果を返す。
/// そろわなければ skip(size) して None。
pub fn load_by_index(
    version: u8, arg: i32, size_read: u16, form_present: bool, item_present: bool,
    result_id: i32, mut ev: impl FnMut(&str),
) -> Option<i32> {
    let mut size: u16 = 0x1c;
    if version >= 0x2a {
        ev("r:size:2");
        size = size_read;
    }
    ev("rid");
    ev("ridx");
    if form_present && item_present {
        ev(&format!("v08:{}", arg));
        return Some(result_id);
    }
    ev(&format!("skip:{}", size));
    None
}

/// 0x006ba940: 基底処理の後、ID（強制フラグ付き）を読み actorId へ、loaded(1) を読む。
/// ID が 0 で強制でなければ value54(4), position(12), rotation(12) を読み pending=0、
/// そうでなければ pending=1。pending を返す。
pub fn load_actor_ref(id: u32, forced: bool, mut ev: impl FnMut(&str)) -> u8 {
    ev("base");
    ev("rid");
    ev("r:loaded:1");
    if id == 0 && !forced {
        ev("r:value54:4");
        ev("r:pos:12");
        ev("r:rot:12");
        0
    } else {
        1
    }
}

/// 0x006a8e80: 初期化と基底処理の後、unka0(4), unk80(4) を読み、版<0x64 で unk84(4)、
/// unka4(4) をストリームから、unka8(4) を読む。unka4==2 なら追加で読み unkb8 とする。
pub fn load_form_fields(
    version: u8, a4_value: i32, extra_value: i32, mut ev: impl FnMut(&str),
) -> Option<i32> {
    ev("init");
    ev("base");
    ev("r:a0:4");
    ev("r:80:4");
    if version < 0x64 {
        ev("r:84:4");
    }
    ev("r:a4:4");
    ev("r:a8:4");
    if a4_value == 2 {
        ev("r:val:4");
        return Some(extra_value);
    }
    None
}

/// 0x006b1aa0: unk20(4), unk24(1) を書き、版>=0x72 で unk08(4) を書く。
pub fn save_small_fields(version: u8, mut ev: impl FnMut(&str)) {
    ev("w:20:4");
    ev("w:24:1");
    if version >= 0x72 {
        ev("w:08:4");
    }
}

/// 0x006b47d0: 基底処理の後 value(4) を読む。版>=0x37 で mode(1) と ID を読み、
/// ID が 0 でなければフォームを解決する。
pub fn load_effect_form(version: u8, read_id: u32, mut ev: impl FnMut(&str)) {
    ev("base");
    ev("r:value:4");
    if version >= 0x37 {
        ev("r:mode:1");
        ev("rid");
        if read_id != 0 {
            ev(&format!("resolve:{}", read_id));
        }
    }
}

/// 0x006bb710: 基底処理の後、フォームID（無ければ0）を書き、
/// 版>=0x40 で unk50(4), unk54(4) を書く。
pub fn save_form_ref(version: u8, form_id: Option<u32>, mut ev: impl FnMut(&str)) {
    ev("base");
    ev(&format!("wid:{}", form_id.unwrap_or(0)));
    if version >= 0x40 {
        ev("w:50:4");
        ev("w:54:4");
    }
}
