//! 第一群その5: 保存・読み込み系。書込・読込ストリームは seam イベントで受け取る。

/// 0x006ba8b0: 基底保存→id 書込→flag 書込。参照が無い場合だけ残り3項目も書く。
pub fn save_with_ref(reference: Option<i32>, mut event: impl FnMut(&str)) {
    event("base");
    event("writeId");
    event("writeFlag");
    if reference.is_none() {
        event("writeScalar");
        event("writeFirst");
        event("writeSecond");
    }
}

/// 0x006b4760: 基底保存→value 書込。version>=55 で state と id を追加する。
pub fn save_hit(version: u8, form_id: Option<i32>, mut event: impl FnMut(&str)) {
    event("base");
    event("writeValue");
    if version >= 55 {
        event("writeState");
        if form_id.is_some() {
            event("writeId");
        } else {
            event("writeId0");
        }
    }
}

/// 0x006a7820: 基底読込の後、version>=55 かつ id!=-1 のとき生成して差し替え、
/// 差し替え後の object を破棄・解放する。戻り値は保持される object。
pub fn load_owned(
    version: u8,
    id: i32,
    created: Option<i32>,
    existing: Option<i32>,
    mut event: impl FnMut(&str),
) -> Option<i32> {
    event("base");
    let mut object = existing;
    if version >= 55 && id != -1 {
        if created.is_some() {
            object = created;
        }
        if object.is_some() {
            event("destroy");
            event("free");
        }
    }
    object
}

/// 0x006b4980: object 側の型検査と shader 有無で valid を決め、bind53 は常時、
/// valid のときだけ bind54 と apply55 を行う。
pub fn load_hit(object_ok: bool, cell_type: Option<i32>, shader_ok: bool, mut event: impl FnMut(&str)) -> bool {
    let mut valid = true;
    if !object_ok || cell_type != Some(6) {
        valid = false;
    }
    if !shader_ok {
        valid = false;
    }
    event("bind53");
    if valid {
        event("bind54");
        event("apply55");
    }
    valid
}

/// 0x006a37f0: source があり変換できれば対象に 2 を設定し、データがあればフィールドへ書き込む。
/// commit・保存3件・finish(1) は常時行う（原典では commit は item の有無によらず呼ばれる）。
pub fn save_item(has_source: bool, cast_target: Option<i32>, data_present: Option<i32>, mut event: impl FnMut(&str)) {
    if has_source && cast_target.is_some() {
        event("set2");
    }
    if data_present.is_some() {
        event("writeField");
    }
    event("commit");
    event("saveObj");
    event("saveFirst");
    event("saveSecond");
    event("finish1");
}

/// 0x006b1c00: ファイル処理の後、保存 id が 0 でなければ解決し、結果を保持して返す。
pub fn resolve_reference(saved_id: u32, resolve: impl Fn(u32) -> Option<i32>, mut event: impl FnMut(&str)) -> Option<i32> {
    event("load");
    if saved_id != 0 {
        resolve(saved_id)
    } else {
        None
    }
}
