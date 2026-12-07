//! アニメーションキー種別ごとのコールバック表登録の下書き。
//!
//! 各登録関数は「登録済みなら 0 を返して何もしない。そうでなければ
//! 登録済みにし、スロット群へコールバック識別子とキーサイズを書き込み、
//! 必要なら追加の登録呼び出しを行って 1 を返す」という共通形を持つ。
//! スロットはアドレス数値で識別し、書き込み順序は元の順序どおりに保つ。

use std::collections::BTreeMap;

/// コールバック登録の状態。
#[derive(Debug, Default)]
pub struct CallbackRegistry {
    /// 登録済みかどうか。
    pub registered: bool,
    /// スロットアドレス → コールバック識別子（None は空き）。
    pub slots: BTreeMap<u32, Option<&'static str>>,
    /// サイズスロットアドレス → 値。
    pub sizes: BTreeMap<u32, u32>,
    /// 追加登録呼び出しの引数記録。
    pub register_calls: Vec<(u32, u32)>,
    /// 表番号→スロット番号→識別子（表形式で持つ種別用）。
    pub table_slots: BTreeMap<(u8, u8), Option<&'static str>>,
    /// 表形式種別のキーサイズ。
    pub table_key_size: Option<u32>,
    /// 番号付きコールバック列（列形式で持つ種別用）。
    pub list_callbacks: Vec<Option<&'static str>>,
    /// 列形式種別のフラグ値。
    pub list_flags: u32,
}

impl CallbackRegistry {
    pub fn set(&mut self, addr: u32, name: &'static str) {
        self.slots.insert(addr, Some(name));
    }
    pub fn clear(&mut self, addr: u32) {
        self.slots.insert(addr, None);
    }
    pub fn size(&mut self, addr: u32, v: u32) {
        self.sizes.insert(addr, v);
    }
}

/// 浮動小数キー種別の登録。
pub fn register_float_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d28);
    r.clear(0x011f_3c08);
    r.clear(0x011f_3b78);
    r.set(0x011f_3db8, "LoadFloatKeys");
    r.set(0x011f_3a58, "SaveKeys");
    r.set(0x011f_39c8, "op_26f80");
    r.set(0x011f_3938, "AllocateTempArray");
    r.set(0x011f_38a8, "op_2a600");
    r.size(0x011f_375a, 0x10);
    r.set(0x011f_3c98, "op_26fe0");
    r.set(0x011f_3ae8, "op_26f30");
    r.set(0x011f_3788, "op_29680");
    r.set(0x011f_3818, "op_27080");
    1
}

/// コールバック 5 件の種別の登録。
pub fn register_callback_set_b(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.set(0x011f_3dc8, "Callback1");
    r.set(0x011f_3a68, "Callback2");
    r.set(0x011f_39d8, "Callback3");
    r.set(0x011f_3948, "Callback4");
    r.set(0x011f_38b8, "Callback5");
    r.size(0x011f_375e, 0x10);
    r.register_calls.push((1, 0));
    1
}

/// ベジェ位置キー種別の登録。
pub fn register_bezier_pos_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.set(0x011f_3dd0, "LoadBezPosKeys");
    r.set(0x011f_3a70, "SaveKeyArray");
    r.set(0x011f_39e0, "op_27b60");
    r.set(0x011f_3950, "AllocateElem64Array");
    r.set(0x011f_38c0, "op_2a600");
    r.size(0x011f_3760, 0x40);
    r.register_calls.push((1, 2));
    1
}

/// テーブル群を持つ種別の登録（各表のスロット 4 を中心に初期化する）。
/// 表 10・8・1 のスロット 4 を空にし、登録済みにしてから各表のスロット 4 へ
/// コールバックを入れ、キーサイズ 20 を記録し、表 7 のスロット 4 を空にする。
pub fn register_table_set(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.table_slots.insert((10, 4), None);
    r.table_slots.insert((8, 4), None);
    r.table_slots.insert((1, 4), None);
    r.registered = true;
    r.table_slots.insert((11, 4), Some("Fn11"));
    r.table_slots.insert((3, 4), Some("Fn3"));
    r.table_slots.insert((5, 4), Some("Fn5"));
    r.table_slots.insert((2, 4), Some("Fn2"));
    r.table_slots.insert((4, 4), Some("Fn4"));
    r.table_key_size = Some(20);
    r.table_slots.insert((7, 4), None);
    r.table_slots.insert((6, 4), Some("Fn6"));
    r.table_slots.insert((0, 4), Some("Fn0"));
    r.table_slots.insert((9, 4), Some("Fn9"));
    1
}

/// 36 バイト要素種別の登録。
pub fn register_elem36_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d58);
    r.clear(0x011f_3c38);
    r.clear(0x011f_3ba8);
    r.set(0x011f_3de8, "op_290a0");
    r.set(0x011f_3a88, "op_28ed0");
    r.set(0x011f_39f8, "CopyBlk36");
    r.set(0x011f_3968, "op_28f00");
    r.set(0x011f_38d8, "op_2a600");
    r.size(0x011f_3766, 0x24);
    r.set(0x011f_3cc8, "CallSpawnTarget");
    r.set(0x011f_3b18, "CompareBounds");
    r.set(0x011f_37b8, "op_28dc0");
    r.set(0x011f_3848, "op_28f50");
    1
}

/// 曲線操作種別の登録。
pub fn register_curve_ops(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.set(0x011f_3e28, "op_e7cd40");
    r.set(0x011f_3ac8, "op_29680");
    r.set(0x011f_3a38, "op_29680_b");
    r.set(0x011f_39a8, "op_e7cd40_b");
    r.set(0x011f_3918, "op_29680_c");
    r.size(0x011f_3776, 8);
    r.register_calls.push((5, 0));
    1
}

/// 色キー種別の登録。
pub fn register_color_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.clear(0x011f_3d68);
    r.clear(0x011f_3c48);
    r.clear(0x011f_3bb8);
    r.clear(0x011f_37c8);
    r.clear(0x011f_3858);
    r.registered = true;
    r.set(0x011f_3df8, "op_e7cd40");
    r.set(0x011f_3a98, "op_29680");
    r.set(0x011f_3a08, "op_29680");
    r.set(0x011f_3978, "op_e7cd40");
    r.set(0x011f_38e8, "op_29680");
    r.size(0x011f_376a, 0x14);
    r.set(0x011f_3cd8, "CopyGlobalsToBuffer");
    r.set(0x011f_3b28, "CompareHelpers");
    1
}

/// 72 バイト要素種別の登録。
pub fn register_elem72_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.clear(0x011f_3d60);
    r.clear(0x011f_3c40);
    r.clear(0x011f_3bb0);
    r.registered = true;
    r.set(0x011f_3df0, "op_2a070");
    r.set(0x011f_3a90, "op_2a0e0");
    r.set(0x011f_3a00, "CopyKeyData");
    r.set(0x011f_3970, "op_29db0");
    r.set(0x011f_38e0, "op_2a600");
    r.size(0x011f_3768, 0x48);
    r.set(0x011f_3cd0, "op_29b10");
    r.set(0x011f_3b20, "op_29c20");
    r.set(0x011f_37c0, "DispatchEntryCallbacks");
    r.set(0x011f_3850, "UpdateArrayElements");
    1
}

/// クォータニオン補間種別の登録。
pub fn register_quat_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.clear(0x011f_3d6c);
    r.clear(0x011f_3c4c);
    r.clear(0x011f_3bbc);
    r.clear(0x011f_37cc);
    r.registered = true;
    r.set(0x011f_3dfc, "op_2a320");
    r.set(0x011f_3a9c, "op_2cfd0");
    r.set(0x011f_3a0c, "op_2ab10");
    r.set(0x011f_397c, "op_2a1b0");
    r.set(0x011f_38ec, "op_2a600");
    r.size(0x011f_376b, 0x14);
    r.set(0x011f_3cdc, "InterpolateQuaternion");
    r.set(0x011f_3b2c, "op_2a1a0");
    r.set(0x011f_385c, "op_2a390");
    1
}

/// 8 バイト要素種別（第 1 形）の登録。
pub fn register_elem8_keys_a(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.clear(0x011f_3d24);
    r.clear(0x011f_3c04);
    r.clear(0x011f_3b74);
    r.registered = true;
    r.set(0x011f_3db4, "CreateInitializedElems");
    r.set(0x011f_3a54, "op_2d230");
    r.set(0x011f_39c4, "CopyFloat2");
    r.set(0x011f_3934, "AllocateArr8Array");
    r.set(0x011f_38a4, "op_2a600");
    r.size(0x011f_3759, 8);
    r.set(0x011f_3c94, "op_2a560");
    r.set(0x011f_3ae4, "op_2d1d0");
    r.set(0x011f_3784, "op_29680");
    r.set(0x011f_3814, "op_2a620");
    1
}

/// 頂点記録種別の登録。
pub fn register_vertex_records(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.set(0x011f_3dcc, "CreateVertexRecords");
    r.set(0x011f_3a6c, "op_2d470");
    r.set(0x011f_39dc, "op_2a7b0");
    r.set(0x011f_394c, "AllocateTempArray");
    r.set(0x011f_38bc, "op_2a600");
    r.size(0x011f_375f, 0x10);
    r.register_calls.push((1, 1));
    1
}

/// コールバック列を持つ種別の登録。登録済みにし、0〜2 番を空に、
/// 3〜7 番へコールバックを入れ、フラグに 0x14 を記録してから、
/// 8〜11 番へコールバックを入れる。
pub fn register_callback_list(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.list_callbacks = vec![
        None,
        None,
        None,
        Some("op_2abc0"),
        Some("op_2d690"),
        Some("op_2ab10"),
        Some("op_2ab40"),
        Some("op_2a600"),
    ];
    r.list_flags = 0x14;
    r.list_callbacks.extend_from_slice(&[
        Some("op_2ab90"),
        Some("op_2d680"),
        Some("op_2d670"),
        Some("op_2ac30"),
    ]);
    1
}

