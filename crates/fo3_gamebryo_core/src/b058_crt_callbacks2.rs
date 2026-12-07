//! コールバック表登録（後半）の下書き。

use super::b058_crt_callbacks::CallbackRegistry;

/// ベジェ 76 バイト種別の登録。
pub fn register_bezier76_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.set(0x011f_3dd4, "AllocateElement76Array");
    r.set(0x011f_3a74, "op_2bb60");
    r.set(0x011f_39e4, "CopyFloatBlock");
    r.set(0x011f_3954, "AllocateBezierKeys");
    r.set(0x011f_38c4, "op_2a600");
    r.size(0x011f_3761, 0x4c);
    r.register_calls.push((1, 3));
    1
}

/// ベジェ回転キー種別の登録。
pub fn register_bezier_rot_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d5c);
    r.clear(0x011f_3c3c);
    r.clear(0x011f_3bac);
    r.set(0x011f_3dec, "op_2c420");
    r.set(0x011f_3a8c, "op_2c490");
    r.set(0x011f_39fc, "op_2bbf0");
    r.set(0x011f_396c, "op_2be60");
    r.set(0x011f_38dc, "op_2a600");
    r.size(0x011f_3767, 0x40);
    r.set(0x011f_3ccc, "InvokeSpawnTarget");
    r.set(0x011f_3b1c, "BezRotKeyEqual");
    r.set(0x011f_37bc, "op_2c130");
    r.set(0x011f_384c, "op_2c1b0");
    1
}

/// キーフレーム 28 バイト種別の登録。
pub fn register_keyframe28_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d2c);
    r.clear(0x011f_3c0c);
    r.clear(0x011f_3b7c);
    r.set(0x011f_3dbc, "AllocateKeyframeElements");
    r.set(0x011f_3a5c, "op_2cb50");
    r.set(0x011f_39cc, "CopyFloat7");
    r.set(0x011f_393c, "AllocateElem28Array");
    r.set(0x011f_38ac, "op_2a600");
    r.size(0x011f_375b, 0x1c);
    r.set(0x011f_3c9c, "op_2c610");
    r.set(0x011f_3aec, "op_2c550");
    r.set(0x011f_378c, "op_2c7a0");
    r.set(0x011f_381c, "op_2c890");
    1
}

/// バイト選択種別の登録。
pub fn register_byte_select_keys(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3dac);
    r.clear(0x011f_3c8c);
    r.clear(0x011f_3bfc);
    r.set(0x011f_3e3c, "op_2cdc0");
    r.set(0x011f_3adc, "op_2cc60");
    r.set(0x011f_3a4c, "op_2cc10");
    r.set(0x011f_39bc, "AllocateArr8Array");
    r.set(0x011f_392c, "op_2a600");
    r.size(0x011f_377b, 8);
    r.set(0x011f_3d1c, "SelectByteByThreshold");
    r.set(0x011f_3b6c, "op_2cc30");
    r.set(0x011f_380c, "op_29680");
    r.set(0x011f_389c, "op_2ccd0");
    1
}

/// ペイロード選択種別（第 1 形）の登録。
pub fn register_payload_select_a(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d7c);
    r.clear(0x011f_3c5c);
    r.clear(0x011f_3bcc);
    r.clear(0x011f_37dc);
    r.set(0x011f_3e0c, "op_2cf60");
    r.set(0x011f_3aac, "op_2cfd0");
    r.set(0x011f_3a1c, "op_2ab10");
    r.set(0x011f_398c, "op_2ced0");
    r.set(0x011f_38fc, "op_2a600");
    r.size(0x011f_376f, 0x14);
    r.set(0x011f_3cec, "SelectPayloadByThreshold");
    r.set(0x011f_3b3c, "op_2a1a0");
    r.set(0x011f_386c, "op_2d000");
    1
}

/// 8 バイト要素種別（第 2 形）の登録。
pub fn register_elem8_keys_b(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.clear(0x011f_3d34);
    r.clear(0x011f_3c14);
    r.registered = true;
    r.clear(0x011f_3b84);
    r.set(0x011f_3dc4, "CreateInitializedElems");
    r.set(0x011f_3a64, "op_2d230");
    r.set(0x011f_39d4, "CopyFloat2");
    r.set(0x011f_3944, "AllocateArr8Array");
    r.set(0x011f_38b4, "op_2a600");
    r.size(0x011f_375d, 8);
    r.set(0x011f_3ca4, "op_2d200");
    r.set(0x011f_3af4, "op_2d1d0");
    r.set(0x011f_3794, "op_29680");
    r.set(0x011f_3824, "InsertKeyPair");
    1
}

/// ペイロード選択種別（第 2 形）の登録。
pub fn register_payload_select_b(r: &mut CallbackRegistry) -> i32 {
    if r.registered {
        return 0;
    }
    r.registered = true;
    r.clear(0x011f_3d64);
    r.clear(0x011f_3c44);
    r.clear(0x011f_3bb4);
    r.set(0x011f_3df4, "op_2abc0");
    r.set(0x011f_3a94, "op_2d690");
    r.set(0x011f_3a04, "op_2ab10");
    r.set(0x011f_3974, "op_2ab40");
    r.set(0x011f_38e4, "op_2a600");
    r.size(0x011f_3769, 0x14);
    r.set(0x011f_3cd4, "SelectPayloadByThreshold");
    r.set(0x011f_3b24, "op_2d680");
    r.set(0x011f_37c4, "op_2d670");
    r.set(0x011f_3854, "op_2d6c0");
    1
}

