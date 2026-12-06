//! m06: 登録オブジェクト／解放／各種コンストラクタの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m06.rs

#[cfg(test)]
#[path = "m06_tests.rs"]
mod tests;

// ================= 0x00425620 =================

/// 登録オブジェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegisteredObject {
    /// 参照数（基底コンストラクタで 0）。
    pub references: i32,
    /// 名前（確保・複写された文字列）。
    pub name: String,
    /// ペイロード id。
    pub payload: u32,
    /// レジストリ登録の結果。
    pub registered: bool,
    /// 有効フラグ。
    pub active: bool,
}

impl RegisteredObject {
    /// コンストラクタ（0x00425620）。
    ///
    /// トレース: 基底コンストラクタが参照数を 0 にし大域カウンタ
    /// （シームのセル）を原子的に増やす。ペイロードは初期化子で設定。
    /// 本文で名前を長さ+1 で確保・複写し、レジストリへ登録（シーム、
    /// モード 0）した結果を registered へ、最後に active=false を書く。
    pub fn new(
        source: &str,
        payload: u32,
        self_id: u32,
        global_counter: &mut i32,
        registry_insert: &mut dyn FnMut(&str, u32, u32) -> bool,
    ) -> Self {
        let references = 0;
        *global_counter += 1;
        let name = source.to_string();
        let registered = registry_insert(&name, self_id, 0);
        RegisteredObject { references, name, payload, registered, active: false }
    }
}

// ================= 0x004256f0 =================

/// 解放対象の所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReleaseOwner {
    /// +0x08（解放・通知される id）。
    pub field_08: u32,
    /// +0x0C（仮想呼び出し先 id）。
    pub field_0c: u32,
    /// +0x10。
    pub field_10: u32,
    /// +0x11 のバイト。
    pub field_11: u8,
}

/// 所有者の解放処理（0x004256f0）。
///
/// トレース: ガード（シーム、最初に enter・最後に exit）を張り、
/// +0x11 が 0 で +0x10 があれば警告（シーム）する。+0x10 があれば
/// 管理者経由の vf14（シーム）を呼ぶ。+0x08 は常時解放（シーム）
/// する。+0x0C があればその仮想スロット 0（シーム、引数 1）を呼ぶ。
pub fn release_owner(owner: &ReleaseOwner, event: &mut dyn FnMut(&'static str, u32)) {
    event("guard_enter", 0);
    if owner.field_11 == 0 && owner.field_10 != 0 {
        event("warn", owner.field_08);
    }
    if owner.field_10 != 0 {
        event("vf14", owner.field_08);
    }
    event("free", owner.field_08);
    if owner.field_0c != 0 {
        event("vf00", owner.field_0c);
    }
    event("guard_exit", 0);
}

// ================= 0x004258e0 =================

/// 引数付きコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArgCtor {
    /// 基底へ渡した引数。
    pub base_arg: i32,
    /// +0x0C。
    pub field_0c: i32,
    /// +0x30 のオブジェクト id。
    pub field_30: u32,
    /// +0x34。
    pub field_34: bool,
}

impl ArgCtor {
    /// コンストラクタ（0x004258e0）。
    ///
    /// トレース: 基底を引数で初期化し、+0x30 を既定初期化の後に
    /// オブジェクトで上書き、+0x34 は false、本文最後に +0x0C へ 5。
    pub fn new(object: u32, arg: i32) -> Self {
        ArgCtor { base_arg: arg, field_0c: 5, field_30: object, field_34: false }
    }
}

// ================= 0x00425c20 =================

/// テクスチャ解放対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextureRelease {
    /// +0x28。
    pub field_28: u32,
    /// +0x2C。
    pub field_2c: u32,
    /// +0x30。
    pub field_30: u32,
    /// +0x34 のフラグ群。
    pub flags: u32,
}

/// テクスチャ解放処理（0x00425c20）。
///
/// トレース: フラグ 1 が無く +0x30 があれば、+0x2C があれば
/// (field_30, field_2c) で、無く +0x28 があれば (field_30, 0) で
/// 読み込み側シームを呼ぶ。+0x2C がありフラグ 4 があればフラグ 4 を
/// 消してから解放シームを呼ぶ。最後に仮想スロット（シーム）を呼ぶ。
pub fn texture_release(obj: &mut TextureRelease, event: &mut dyn FnMut(&'static str, u32, u32)) {
    if obj.flags & 1 == 0 && obj.field_30 != 0 {
        if obj.field_2c != 0 {
            event("load", obj.field_30, obj.field_2c);
        } else if obj.field_28 != 0 {
            event("load", obj.field_30, 0);
        }
    }
    if obj.field_2c != 0 && obj.flags & 4 != 0 {
        obj.flags &= !4;
        event("release", obj.field_2c, 0);
    }
    event("v28", 0, 0);
}

// ================= 0x00425cc0 =================

/// キューファイルのコンストラクタ対象。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueuedFileCtor {
    /// 基底へ渡した引数 a。
    pub base_arg: i32,
    /// 名前（設定シームへ渡した文字列）。
    pub name: String,
    /// +0x34。
    pub field_34: i32,
    /// +0x38（引数 b）。
    pub field_38: i32,
    /// フラグ群。
    pub flags: u32,
}

impl QueuedFileCtor {
    /// コンストラクタ（0x00425cc0）。
    ///
    /// トレース: 基底を a で初期化し、+0x34=0、+0x38=b、フラグ=0。
    /// 名前設定（シーム）、値設定（シーム、0）の順に呼び、f1 で
    /// フラグ 1 を、f2 でフラグ 2 を立てる／消す。
    pub fn new(
        name: &str,
        a: i32,
        b: i32,
        f1: bool,
        f2: bool,
        event: &mut dyn FnMut(&'static str, i32),
    ) -> Self {
        let mut obj = QueuedFileCtor {
            base_arg: a,
            name: name.to_string(),
            field_34: 0,
            field_38: b,
            flags: 0,
        };
        event("set_name", 0);
        event("set_value", 0);
        if f1 {
            obj.flags |= 1;
        } else {
            obj.flags &= !1;
        }
        if f2 {
            obj.flags |= 2;
        } else {
            obj.flags &= !2;
        }
        obj
    }
}

// ================= 0x00425da0 =================

/// キューモデルのコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QueuedModelCtor {
    /// 基底へ渡したエントリ id。
    pub entry: u32,
    /// ソース名取得シームの結果。
    pub source_name: u32,
    /// 形式種別（+0x38）。
    pub form_type: i32,
    /// フラグ群（+0x3C）。
    pub flags: u8,
}

impl QueuedModelCtor {
    /// コンストラクタ（0x00425da0）。
    ///
    /// トレース: 基底をエントリで初期化し、形式種別とソースを設定、
    /// フラグは 0。本文で名前設定（シーム、ソース名取得シームの結果）、
    /// 値設定（シーム、0）の順に呼び、flag0 でフラグ 1、flag1 で
    /// フラグ 2 を立てる／消す。
    pub fn new(
        entry: u32,
        source_name: u32,
        form_type: i32,
        flag0: bool,
        flag1: bool,
        event: &mut dyn FnMut(&'static str, i32),
    ) -> Self {
        let mut obj = QueuedModelCtor { entry, source_name, form_type, flags: 0 };
        event("set_name", source_name as i32);
        event("set_value", 0);
        if flag0 {
            obj.flags |= 1;
        } else {
            obj.flags &= !1;
        }
        if flag1 {
            obj.flags |= 2;
        } else {
            obj.flags &= !2;
        }
        obj
    }
}
