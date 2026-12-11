//! 正典準拠の実装バッチ1（後半）。規約は batch1.rs の冒頭コメントと同じ。

use crate::canon_impls::batch1::{obj_u32, read_cstr_fix, singleton_by_cell, singleton_by_tag, write_cstr_fix};
use crate::state::{with_state, GameState, ObjKind};

/// 正典: f3staging/f3blk_00460000_o2.cpp の FUN_00476920。
/// ノード名の FixedStringInitializer1546 を生成し、DAT_0106e7c4 から
/// DAT_0106e898 まで 4 バイト間隔のセル列へ順に格納する（全54件）。
/// 名前文字列は正典ソース内のリテラルそのもの。状態レベルでは各名前を
/// fix 空間に実体化（lit_str）し、そのオフセットを対応セルへ書く。
/// 未実行の呼出先: FixedStringInitializer1546 のコンストラクタ本体
/// （文字列の実体化で代替する）。
pub fn slot_00476920() {
    const NAMES: [&str; 54] = [
        "Bip01", "Bip", "Bip01 Head", "Bip01 Neck", "Bip01 Spine", "Bip01 Spine1",
        "magicNode", "SpecialIdle_Cast", "SpecialIdle_AreaEffect", "AttachSound",
        "Sound Marker", "Skinned Decal Node", "Decal Node", "ModelSwapNode", "Open",
        "Close", "DVPG", "Prn", "Weapon", "EditorMarker", "EditorMarker:0",
        "EditorMarker:1", "EditorMarker:2", "ArrowQuiver", "MarkerSource",
        "MarkerTarget", "AttachLight", "skin", "FaceGenEars", "Unequip",
        "LaserSight", "AimSight", "Grass", "Decal", "Permanent Decal", "grabLeft",
        "grabRight", "Arrow:0", "ArrowBone", "BSFaceGenNiNodeBiped",
        "BSFaceGenNiNodeSkinned", "HeadAnims:0", "EntryPoint", "Bip01 L UpperArm",
        "Bip01 L Forearm", "Bip01 R UpperArm", "Bip01 Yaw", "Bip01 Pitch",
        "Bip01 Looking", "Talking", "Camera1st", "Camera3rd",
        "HeadMeshForExport_FaceGenAndMorphs:0", "PinnedLimb",
    ];
    with_state(|st| {
        for (i, name) in NAMES.iter().enumerate() {
            let p = st.env.lit_str(name.as_bytes());
            st.env.set_fix(0x0106e7c4 + 4 * i as u32, p);
        }
    });
}

/// 正典: f3staging/f3blk_00480000_o2.cpp の FUN_0048fb40。
/// FUN_00adaa30(flag) を呼び、flag が真なら g_ptr48 の指す先が無ければ戻り、
/// 参照カウント（対象+0x04）が 1 でなければ DAT_0116d6b3 を真にする。
/// 最後に g_ptr48 = 0。g_ptr48 の格納先アドレスは正典に無いため、
/// 状態レベルでは大域オブジェクトの +0x48 バイトをそのセルとして使う。
/// 未実行の呼出先: FUN_00adaa30。
pub fn slot_0048fb40(a0: bool) {
    with_state(|st| {
        if a0 {
            let gp = obj_u32(st, st.globals_obj, 0x48);
            if gp == 0 {
                return;
            }
            let refcount = obj_u32(st, gp, 0x04);
            if refcount != 1 {
                st.env.set_fix(0x0116d6b3, 1u8);
            }
        }
        if let Some(o) = st.obj_mut(st.globals_obj) {
            o.set_u32(0x48, 0);
        }
    });
}

/// 正典: f3staging/f3blk_00480000_o2.cpp の FUN_0048fee0。
/// GetAdapterManager() の先頭アダプタ名（+0x204）と DAT_0106f7e8 を
/// FUN_00c009eb（文字列比較）で比べ、一致すれば真を返す。それ以外は
/// DAT_0106f7e8 を二重引用符で囲んだ文字列を DAT_0106f7e4 の
/// FUN_00a9da90 へ渡して偽を返す。
/// 未実行の呼出先: GetAdapterManager / FUN_00a9da90。マネージャ取得が
/// 未実行のため真の経路は判定できず、偽の経路（状態書込みなし）を取る。
pub fn slot_0048fee0() -> bool {
    with_state(|st| {
        let _name = read_cstr_fix(st, 0x0106f7e8);
        false
    })
}

/// 正典: f3staging/f3blk_00480000_o2.cpp の FUN_00491390。
/// DAT_01179578 が無ければ new QSingle91 して格納し、それを返す
/// シングルトン取得。戻り値は背骨署名では破棄される。
/// 未実行の呼出先: QSingle91 のコンストラクタ本体。
pub fn slot_00491390() {
    with_state(|st| {
        singleton_by_cell(st, 0x01179578, "QSingle91@00491390");
    });
}

/// 正典: f3staging/f3blk_00520000_o2.cpp の Owner::FUN_00539ff0。
/// name があれば path（this の char[260]）へ複写し、無ければ path[0]=0。
/// その後 table->Open(this, 0) を呼び、成功時のみ table->Notify(this) と
/// table->Finish(this) を呼び、Open の結果を返す。
/// 状態レベルでは path の実体を Object.text とする（a0 は名前文字列への
/// ポインタ: ハンドルの text か fix 空間の C 文字列として読む）。
/// 未実行の呼出先: table->Open / table->Notify / table->Finish。
/// Open の結果が未実行依存のため戻り値は偽とする。
pub fn slot_00539ff0(this: usize, a0: usize) -> bool {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let name = if a0 == 0 {
            String::new()
        } else if st.obj(a0 as u32).is_some() {
            st.obj(a0 as u32).map(|o| o.text.clone()).unwrap_or_default()
        } else {
            read_cstr_fix(st, a0 as u32)
        };
        if let Some(o) = st.obj_mut(h) {
            o.text = name;
        }
        false
    })
}

/// 正典: f3staging/f3blk_005e0000_o2.cpp の Object::FUN_005e31d0。
/// FUN_00bce1f0() のマネージャへ resource（this のメンバー）を
/// FUN_00bce2c0 / FUN_00bce2f0 の順に登録し、どちらか失敗すれば偽。
/// 両方成功したら a = new A、b = new B して真を返す。
/// 未実行の呼出先: FUN_00bce2c0 / FUN_00bce2f0（00bce1f0 の戻す実体上の
/// メソッドで、背骨呼出では結果を取得できない）。登録成否が未実行依存の
/// ため、a/b の確保は行わず戻り値は偽とする。
pub fn slot_005e31d0(this: usize) -> bool {
    let _ = this;
    false
}

/// 正典: f3staging/f3blk_005e0000_o2.cpp の FUN_005e9ad0。
/// Scope9AD0 ガードの下で関数内 static な Singleton9AD0 を返す
/// シングルトン取得。状態レベルではタグ付きオブジェクトを一度だけ確保する。
/// 戻り値は背骨署名では破棄される。未実行の呼出先: Scope9AD0 のRAII本体。
pub fn slot_005e9ad0() {
    with_state(|st| {
        singleton_by_tag(st, "Singleton9AD0@005e9ad0");
    });
}

/// 正典: f3staging/f3blk_00600000_o2.cpp の ResourceOwner::FUN_00609220。
/// HeapContext(0x2d) の下で FUN_00609090 を new し handle へ格納、
/// FUN_00bce1f0() のマネージャへ FUN_00bce2c0 / FUN_00bce2f0 の順に登録し、
/// どちらか失敗すれば偽。成功したら resource+0xc24=0、+0xc28=0、
/// +0xc34=false として真を返す。状態レベルでは資源オブジェクトを確保し
/// handle（this+0x00）へ格納し、3フィールドをゼロ初期化する。
/// 未実行の呼出先: FUN_00bce2c0 / FUN_00bce2f0。登録成否が未実行依存のため
/// 戻り値は偽とする（確保と初期化は正典順どおり先に行う）。
pub fn slot_00609220(this: usize) -> bool {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let res = st.alloc_obj(ObjKind::Generic, 0xc38);
        if let Some(o) = st.obj_mut(res) {
            o.set_u32(0xc24, 0);
            o.set_u32(0xc28, 0);
            o.set_u8(0xc34, 0);
        }
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x00, res);
        }
        false
    })
}

/// 正典: f3staging/f3blk_00600000_o2.cpp の f3m_00617ca0::Owner617CA0
/// コンストラクタ（FUN_00617ca0）。this+0x00=0、this+0x04=0 とし、
/// DAT_00f6a2f8 の Record 配列（全3件、1件 0x1c バイト）について
/// active(+0x00)=false、weight(+0x0c)=0.0、value(+0x08)=0、ref(+0x10)=0
/// を書く。Record の他フィールド（unknown04/14/18）は正典でも書かない。
/// 未実行の呼出先: 無し。
pub fn slot_00617ca0(this: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x00, 0);
            o.set_u32(0x04, 0);
        }
        for i in 0..3u32 {
            let base = 0x00f6a2f8 + 0x1c * i;
            st.env.set_fix(base, 0u8);
            st.env.set_fix(base + 0x08, 0u32);
            st.env.set_fix(base + 0x0c, 0.0f32);
            st.env.set_fix(base + 0x10, 0u32);
        }
    });
}

/// 正典: f3staging/f3blk_00600000_o2.cpp の FUN_00619c40。
/// DAT_01075b24 が非零で、その enabled フィールドが真なら FUN_00683780(0, 0)
/// を呼ぶ。enabled のオフセットは正典に数値が無いため先頭バイト（+0x00）
/// として読む。未実行の呼出先: FUN_00683780（状態書込みは呼出先内部のみ）。
pub fn slot_00619c40() {
    with_state(|st| {
        let mgr: u32 = st.env.fix(0x01075b24);
        if mgr != 0 {
            let _enabled: u8 = st.env.fix(mgr);
        }
    });
}

/// 正典: f3staging/f3blk_00600000_o2.cpp の FUN_0061ab60。
/// TlsReset ガードの下で FUN_00629b00(1, arg) を呼ぶのみ。
/// 未実行の呼出先: TlsReset のRAII本体 / FUN_00629b00（状態書込みなし）。
pub fn slot_0061ab60(a0: i32) {
    let _ = a0;
}

/// 正典: f3staging/f3blk_00600000_o2.cpp の FUN_0061abe0。
/// TagGuard(13) の下で FUN_00629b00(2, 1) を呼ぶのみ。
/// 未実行の呼出先: TagGuard のRAII本体 / FUN_00629b00（状態書込みなし）。
pub fn slot_0061abe0() {}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e2570。
/// HeapScope(0x14) の下で DAT_0108ebbc = new Manager とする。
/// 状態レベルでは Manager の実体オブジェクトを確保しセルへ書く。
/// 未実行の呼出先: HeapScope のRAII本体 / Manager のコンストラクタ本体。
pub fn slot_006e2570() {
    with_state(|st| {
        singleton_by_cell(st, 0x0108ebbc, "Manager@006e2570");
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e4170。
/// 大域の複写のみ: DAT_0116f274 = DAT_0107a2b0、DAT_0116f270 = DAT_0107a21c、
/// DAT_0116efe4 = 0、DAT_0116efe0 = FUN_006e40b0（関数アドレス 0x006e40b0）、
/// DAT_0116f297 = DAT_0107a3ec、DAT_0116f233 = DAT_0107a520。
/// f297/f233 は構造体内のバイトフィールドとして 1 バイト複写とする。
/// 未実行の呼出先: 無し。
pub fn slot_006e4170() {
    with_state(|st| {
        let a: u32 = st.env.fix(0x0107a2b0);
        st.env.set_fix(0x0116f274, a);
        let b: u32 = st.env.fix(0x0107a21c);
        st.env.set_fix(0x0116f270, b);
        st.env.set_fix(0x0116efe4, 0u32);
        st.env.set_fix(0x0116efe0, 0x006e40b0u32);
        let c: u8 = st.env.fix(0x0107a3ec);
        st.env.set_fix(0x0116f297, c);
        let d: u8 = st.env.fix(0x0107a520);
        st.env.set_fix(0x0116f233, d);
    });
}

/// 正典: fallout/misc/main.cpp の FUN_0086d500（@f3 0x006e4240 として検証済）。
/// FUN_00490420(pThis[2], pThis[3]) が失敗したら、DAT_0106f500 を差し込んだ
/// "Failed to initialize renderer.\n%s" を MessageBoxA（標題 "Fallout"）で
/// 表示し ExitProcess(0) する。a0 が pThis（int 配列の先頭）。
/// 未実行の呼出先: FUN_00490420 / MessageBoxA / ExitProcess
/// （成否判定と終了効果はプラットフォーム依存のため実行しない）。
pub fn slot_006e4240(a0: usize) {
    with_state(|st| {
        let h = GameState::handle_of(a0);
        let _p2 = obj_u32(st, h, 0x08);
        let _p3 = obj_u32(st, h, 0x0c);
        let _err = read_cstr_fix(st, 0x0106f500);
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の Owner11::FUN_006e49d0。
/// value は既定で真。DAT_0107a550 が零のときだけ value = argument。
/// DAT_011795c4 が非零ならその FUN_00be8140 / FUN_00be8fd0 / FUN_00be9c30 を
/// 順に呼ぶ。value が真なら DAT_01090ba0.FUN_0086c370()、偽なら
/// DAT_01090ba0.FUN_0086c3a0() を呼び、最後に enabled = value（this の
/// メンバー。オフセットは正典に数値が無いため +0x00 とする）。
/// 未実行の呼出先: FUN_00be8140 / FUN_00be8fd0 / FUN_00be9c30 /
/// FUN_0086c370 / FUN_0086c3a0。
pub fn slot_006e49d0(this: usize, a0: bool) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let gate: u8 = st.env.fix(0x0107a550);
        let value = if gate == 0 { a0 } else { true };
        let _svc: u32 = st.env.fix(0x011795c4);
        if let Some(o) = st.obj_mut(h) {
            o.set_u8(0x00, value as u8);
        }
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e4be0。
/// レジストリ HKLM\Software\Bethesda Softworks\Fallout3 の "Installed Path"
/// を RegOpenKeyExA / RegQueryValueExA で pBuffer（cbBuffer バイト）へ読む。
/// 状態レベルではインストール先の実体として保持済みの exe フォルダ
/// （st.paths.exe_dir）をバッファ（fix 空間の a0、a1 バイト上限）へ書く。
/// 未実行の呼出先: RegOpenKeyExA / RegQueryValueExA / RegCloseKey
/// （レジストリ実アクセスは行わない）。
pub fn slot_006e4be0(a0: usize, a1: u32) {
    with_state(|st| {
        if a0 != 0 && a1 > 0 {
            let dir = st.paths.exe_dir.clone();
            if !dir.is_empty() {
                write_cstr_fix(st, a0 as u32, &dir, a1 as usize);
            }
        }
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e4e40。
/// FUN_00bc8960(DAT_0107a4b4, DAT_0106ceb4, DAT_0107a240, 0x200000) →
/// FUN_00bc85d0(DAT_0107a288) → FUN_00bc85e0(DAT_0107a1d0, DAT_0107a160,
/// DAT_0107a2e4) → FUN_00bc8a10(DAT_0107a2f0, DAT_0107a30c) → FUN_00bcc370()
/// の順序呼出のみで構成され、直接の状態書込みは無い。
/// 未実行の呼出先: 上記5件全て（背骨・生成コードのいずれにも無い）。
pub fn slot_006e4e40() {}
