//! 配線済み init スロット（モデル／生成済み／下書きモデルの実働化）。
//! 大域セルの写像規約: 正典の大域アドレスの下位 12 ビットを、大域
//! オブジェクト（globals_obj）のバイトオフセットとして使う
//! （例: DAT_0107a0dc は +0x0dc、DAT_0106f680 は +0x680）。

use crate::backends::{AudioBackend, InitBackend};
use crate::platform;
use crate::seams::{exec_seams, Phase, SeamDriver};
use crate::state::{with_state, GameState, ObjKind};

/// 大域オブジェクトの u32 フィールドを読む（無ければ 0）。
fn gu32(st: &GameState, off: usize) -> u32 { let g = st.globals_obj; st.obj(g).map(|o| o.u32_at(off)).unwrap_or(0) }
/// 大域オブジェクトの u8 フィールドを読む（無ければ 0）。
fn gu8(st: &GameState, off: usize) -> u8 { let g = st.globals_obj; st.obj(g).map(|o| o.u8_at(off)).unwrap_or(0) }
/// 大域オブジェクトの u32 フィールドへ書く。
fn gset(st: &mut GameState, off: usize, v: u32) { let g = st.globals_obj; if let Some(o) = st.obj_mut(g) { o.set_u32(off, v); } }
/// 大域オブジェクトの f32 フィールドへ書く。
fn gsetf(st: &mut GameState, off: usize, v: f32) { let g = st.globals_obj; if let Some(o) = st.obj_mut(g) { o.set_f32(off, v); } }

/// canon 0x004302c0: シングルトン生成（生成済みコード内部で完結）。
/// 正典 FUN_004302c0 は DAT_0116d6f4 が無ければ new Singleton430 して返す。
pub fn slot_004302c0() {
    with_state(|st| { fo3_generated::m_004302c0::g004302c0_fn_0(&mut st.env); })
}

/// canon 0x0043b7a0: RendererSettingCollection のシングルトン取得。正典
/// FUN_0043b7a0 は「無ければ生成して大域へ格納し、それを返す」本体で、生成
/// モジュールの fn_0 がその対応物（コンストラクタ m_..._1 は空）。戻り値は fn_0 の返すポインタ（null は 0 へ読み替える）。
pub fn slot_0043b7a0() -> usize {
    with_state(|st| {
        let p = fo3_generated::m_0043b7a0::g0043b7a0_fn_0(&mut st.env);
        if p == fo3_generated::env::PTR_NULL { 0 } else { p as usize }
    })
}

/// canon 0x005f1140: 角度大域3件の cos を計算して true を返す（生成済み）。
pub fn slot_005f1140() -> bool {
    with_state(|st| fo3_generated::m_005f1140::g005f1140_fn_0(&mut st.env))
}

/// canon 0x00aa5e70: 大域状態の初期化（下書き wv-b27 m1 の global_init を実働化）。
/// 正典: リセット呼出 FUN_00aa5d10 の後、引数の4バイト（a0..a3）を DAT_01066650..53 へ、コールバック a4 を DAT_0116d6ac へ格納し、DAT_01090bbc の24バイト表をゼロ化し、DAT_01090bd4 へ DAT_0116d6c4 を複写する。
pub fn slot_00aa5e70(a0: u8, a1: u8, a2: u8, a3: u8, a4: u32) {
    with_state(|st| {
        crate::gentable::exec_generated(0x00aa5d10, &mut st.env);
        let g = st.globals_obj;
        if g == 0 { return; }
        let tail_src = gu32(st, 0x6c4);
        if let Some(o) = st.obj_mut(g) {
            o.set_u8(0x650, a0);
            o.set_u8(0x651, a1);
            o.set_u8(0x652, a2);
            o.set_u8(0x653, a3);
            o.set_u32(0x6ac, a4);
            for i in 0..24 { o.set_u8(0xbbc + i, 0); }
            o.set_u32(0xbd4, tail_src);
        }
    })
}

/// canon 0x005cc010: メモリ文脈オブジェクトの割当（下書き v005cc010 の実働化）。
/// 正典: DAT_01074570 = new FUN_005c9200（0x214 バイト）。割当は st.memctx.alloc で実体化し、ハンドルを大域セル +0x570 へ格納する。
pub fn slot_005cc010() {
    with_state(|st| {
        let h = st.memctx.alloc(0x214);
        gset(st, 0x570, h);
    })
}

/// canon 0x006e4c30: ユーザパス解決（モデル user_paths の実働化）。
/// 正典のサフィックス: CSIDL 28 へ "\\Fallout3\\" を足して大域1、CSIDL 5 へ "\\My Games\\" と "Fallout3\\" を足して大域2とし、各段階で実生成する。フォールバック先（DAT_00e11110）は文字列表で未回収のため exe フォルダで代替する。作業パスは大域2＋FALLOUT.INI で、無ければ exe 側の Fallout_default.ini を実コピーする。
pub fn slot_006e4c30(_a0: usize) {
    with_state(|st| {
        let exe_dir = st.paths.exe_dir.clone();
        let doc28 = platform::shell_folder(28).unwrap_or_default();
        let doc5 = platform::shell_folder(5).unwrap_or_default();
        let use_my_games = platform::registry_game_key_exists();
        let g1 = if use_my_games { format!("{}\\Fallout3\\", doc28) } else { exe_dir.clone() };
        let g2 = if use_my_games { format!("{}\\My Games\\Fallout3\\", doc5) } else { exe_dir.clone() };
        let target_ini = format!("{}{}", g2, platform::INI_NAME);
        let mut log: Vec<String> = Vec::new();
        let mut reg_check = || platform::registry_game_key_exists();
        let mut shell_folder = |csidl: i32| match csidl { 28 => doc28.clone(), _ => doc5.clone() };
        let target_check = target_ini.clone();
        let mut file_check = move || if std::path::Path::new(&target_check).exists() { 0 } else { -1 };
        fo3_script::reatk_6e_b1a::m02::user_paths(&mut log, &mut reg_check, &mut shell_folder, &mut file_check);
        if use_my_games {
            let _ = std::fs::create_dir_all(&g1);
            let _ = std::fs::create_dir_all(&g2);
        }
        st.paths.global1 = g1;
        st.paths.global2 = g2.clone();
        st.paths.working = target_ini.clone();
        if !std::path::Path::new(&target_ini).exists() {
            let default_ini = format!("{}Fallout_default.ini", exe_dir);
            if std::path::Path::new(&default_ini).exists() {
                let _ = std::fs::copy(&default_ini, &target_ini);
            }
        }
    })
}

/// canon 0x006ecb50: シングルトン取得（モデル singleton_get の実働化）。
/// 正典の State は vtable を含め 0x114 バイトで、コンストラクタはテーブル DAT_00e11338 を先頭へ置き +0x108/+0x10c/+0x110 を 0 にする。生成は実働 Env の fixture 上へ実体化する。
pub fn slot_006ecb50() {
    with_state(|st| {
        let pre = if st.singleton_6ecb50.is_none() {
            let base = st.env.alloc(0x114);
            let need = base as usize + 0x114;
            if st.env.fixture.len() < need { st.env.fixture.resize(need, 0); }
            st.env.set_fix::<u32>(base, 0x00e11338);
            Some(base)
        } else { None };
        let create = move || pre.unwrap_or(0);
        fo3_script::nextwave_6e_b140::forward_ops::singleton_get(&mut st.singleton_6ecb50, &create);
    })
}

/// canon 0x006e9720: 音響システム生成（モデル audio_system_new の実働化）。
/// counter は正典が読む大域 DAT_0106cd30（HW スレッド数）で、実値として st.processors を渡す。モデルが書き戻す大域 DAT_0107a304（st.global_a304）は生成の冒頭で 0 にされる。音響マネージャ実体を確保し、結果の AudioSystem を st.audio へ格納する。
pub fn slot_006e9720(_this: usize, a0: u32, a1: u32) {
    let mut a304 = 0u32;
    let sys = with_state(|st| {
        let counter = st.processors;
        let obj = st.alloc_obj(ObjKind::AudioManager, 0x100);
        let mut backend = AudioBackend { st, obj };
        fo3_script::reatk_6e_b1d::m01::audio_system_new(a0, a1, counter, &mut a304, &mut backend)
    });
    with_state(|st| {
        st.global_a304 = a304;
        st.audio = Some(sys);
    })
}

/// canon 0x004a0370: 文字列の代入（モデル assign_text の実働化）。
/// 正典: this（StringSource212）の +0x08 にある text を出力（a0）へ長さ 0 で渡す。実体は this オブジェクトの text フィールド。
pub fn slot_004a0370(this: usize, _a0: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let text = st.obj(h).map(|o| o.text.clone()).unwrap_or_default();
        fo3_esm::wv_f4a_g1::assign_text(&mut st.text_sink, &text);
    })
}

/// canon 0x0058ee80: マネージャの ensure（モデル ensure_manager の実働化）。
/// 生成された場合は manager_present を立て、実体を確保して大域セル +0xe80 へ格納する。
pub fn slot_0058ee80() {
    with_state(|st| {
        let (created, _tag) = fo3_combat::reatk_b1_580000d::m04::ensure_manager(st.manager_present);
        if created {
            st.manager_present = true;
            let h = st.alloc_obj(ObjKind::Generic, 0x100);
            gset(st, 0xe80, h);
        }
    })
}

/// canon 0x006e9ba0: 描画システム初期化（モデル m06 の実働化）。
/// 純粋部の入力は設定大域 DAT_0106f680/0x0106fa64/0x0106f6ac/0x0106f658/0x0106fac4（キャノピー）とシェーダレベルで、大域オブジェクトの対応オフセットから読む（正典本体は INI を直接読まず設定大域を読む）。状態部は render_globals へ反映し、生成系 seam は実オブジェクト生成として大域オブジェクトの子へ実体化する。
pub fn slot_006e9ba0(_this: usize) {
    with_state(|st| {
        let canopy = gu32(st, 0xac4) != 0;
        st.render_flag_word = fo3_script::reatk_6e_b1c2::m06::render_flags(
            gu32(st, 0x680) as i32, gu32(st, 0xa64) as i32, gu32(st, 0x6ac) as i32,
            gu32(st, 0x658) as i32, canopy, gu32(st, 0xfb0) as i32,
        );
        let extra = fo3_script::reatk_6e_b1c2::m06::extra_bits(gu32(st, 0x890) != 0, gu32(st, 0x8a8) != 0);
        gset(st, 0xba0, extra);
        let camera = if st.render_globals.camera != 0 {
            st.render_globals.camera
        } else {
            st.alloc_obj(ObjKind::Generic, 0x200)
        };
        let source_value = gu32(st, 0xb48);
        let flag_a70 = gu8(st, 0xa70);
        let has_overlay = gu32(st, 0xa80) != 0;
        let mut get_camera = move || camera;
        let mut get_flag_a70 = move || flag_a70;
        let mut log: Vec<String> = Vec::new();
        fo3_script::reatk_6e_b1c2::m06::render_system_init(
            canopy, has_overlay, &mut st.render_globals, &mut get_camera,
            source_value, &mut get_flag_a70, &mut log,
        );
        let g = st.globals_obj;
        for entry in &log {
            if entry.starts_with("create_") {
                let h = st.alloc_obj(ObjKind::Generic, 0x100);
                if let Some(o) = st.obj_mut(g) { o.children.push(h); }
            }
        }
    })
}

/// canon 0x006eb1a0: ワールド／プレイヤー初期化（モデル init_world の実働化）。
/// settings は正典が列挙する10件の設定大域（DAT_0107a294 等）に対応し、INI [General] のデータファイル設定 SDataFile0..9 の実値で構築する。object は DAT_0107a0dc、other は DAT_0107a0e0、引数 e8/e4 は DAT_0107a0e8/DAT_0107a0e4、rate は DAT_0107a4d8、fdcc は DAT_0106fdcc の実値。check_4ac0 は FUN_006e4ac0 の判定材料として既定マスターファイルの実在で代替する。
pub fn slot_006eb1a0(_this: usize, a0: usize) {
    with_state(|st| {
        use fo3_script::reatk_6e_b1d3::m04::{InitState, Setting};
        let object_handle = gu32(st, 0x0dc);
        let object_child0 = if object_handle != 0 {
            st.obj(object_handle).and_then(|o| o.children.first().copied())
        } else { None };
        let mut settings: [Setting; 10] = Default::default();
        for (i, s) in settings.iter_mut().enumerate() {
            let v = st.ini.get_str("General", &format!("SDataFile{}", i), "");
            *s = Setting { is_string: !v.is_empty(), value: v };
        }
        let init = InitState {
            object_present: object_handle != 0, object_child0, settings,
            check_4ac0: std::path::Path::new(&format!("{}Data\\Fallout3.esm", st.paths.exe_dir)).exists(),
            rate: gu32(st, 0x4d8), extra_has16: false, has_fdcc: gu8(st, 0xdcc) != 0,
            table_global: 0, other_global: gu32(st, 0x0e0), arg_e8: gu32(st, 0x0e8), arg_e4: gu32(st, 0x0e4),
        };
        let mut backend = InitBackend { st, scopes: Vec::new(), player: 0 };
        fo3_script::reatk_6e_b1d3::m04::init_world(a0 as u32, &init, &mut backend);
    })
}

/// canon 0x006e80e0: プレイヤー配置（モデル teleport_player の実働化）。
/// pos は引数 a0 の実体の先頭3 float（正典は Point3 を値渡しで受ける）。world_cell は TES 大域 DAT_0107a0d8 の +0x34 セル実体の有無、grid_key は DAT_0106e9cc、回転の大域 DAT_0108ec68 は零点定数。結果の位置はプレイヤー大域 DAT_0107a104 の実体（+0x70）とカメラ実体（+0x58）へ書き戻す。
pub fn slot_006e80e0(a0: usize) {
    with_state(|st| {
        use fo3_script::reatk_6e_b1c::m05::{teleport_player, TeleportEnv};
        let h = GameState::handle_of(a0);
        let pos = st.obj(h).map(|o| [o.f32_at(0), o.f32_at(4), o.f32_at(8)]).unwrap_or([0.0; 3]);
        let tes = gu32(st, 0x0d8);
        let world_cell = tes != 0 && st.obj(tes).map(|o| o.u32_at(0x34) != 0).unwrap_or(false);
        let grid_cell = tes != 0 && st.obj(tes).map(|o| o.u32_at(0x08) != 0).unwrap_or(false);
        let env = TeleportEnv { world_cell, grid_cell, grid_key: gu32(st, 0x9cc), global_rot: [0.0; 3] };
        let mut log: Vec<String> = Vec::new();
        let out = teleport_player(pos, &env, &mut log);
        let player = gu32(st, 0x104);
        if let Some(o) = st.obj_mut(player) {
            o.set_f32(0x70, out[0]); o.set_f32(0x74, out[1]); o.set_f32(0x78, out[2]); o.set_f32(0x7c, env.global_rot[2]);
        }
        let cam = st.render_globals.camera;
        if let Some(o) = st.obj_mut(cam) {
            o.set_f32(0x58, out[0]); o.set_f32(0x5c, out[1]); o.set_f32(0x60, out[2]);
        }
    })
}

/// canon 0x007f9d50: ハンドル待機とクリア（モデル wait_and_clear_7f9d50）。
/// Bag は this 実体のバイト列からモデル規約（語単位）で構築し、wait クロージャは backends::wait_worker で実体化する。フィールド: ハンドル +0x08、保留フラグ +0x20。
pub fn slot_007f9d50(this: usize) {
    with_state(|st| {
        use fo3_gamebryo_core::b117::model::Bag;
        let h = GameState::handle_of(this);
        let (handle, pending) = st.obj(h).map(|o| (o.u32_at(0x08), o.u8_at(0x20) != 0)).unwrap_or((0, false));
        let mut bag = Bag::new();
        bag.set_u32(0x08, handle);
        bag.set_bool(0x20, pending);
        fo3_gamebryo_core::b117::m2_small::wait_and_clear_7f9d50(&mut bag, |key| {
            crate::backends::wait_worker(key);
        });
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x08, bag.u32_at(0x08));
            o.set_u8(0x20, bag.bool_at(0x20) as u8);
        }
    })
}

/// canon 0x007facb0: ワーカースレッド生成（モデル v007facb0 の実働化）。
/// 既定優先度は正典の大域 DAT_0108ebdc の実値（大域 +0xbdc）。ログの各段を実体化する: 生成は spawn_worker、flag は this の +0x22 へ、優先度は +0x24 へ書き、待機は wait_worker で行う。
pub fn slot_007facb0(this: usize, _a0: usize, a1: bool, a2: i32) {
    with_state(|st| {
        let default_priority = gu32(st, 0xbdc) as i32;
        let mut log: Vec<String> = Vec::new();
        fo3_gamebryo_core::reatk_b1_7e0000::m01::v007facb0(a1, a2, default_priority, &mut log);
        let h = GameState::handle_of(this);
        for entry in &log {
            if entry == "create_suspended" {
                crate::backends::spawn_worker(h);
            } else if entry.starts_with("flag:") {
                if let Some(o) = st.obj_mut(h) { o.set_u8(0x22, a1 as u8); }
            } else if let Some(p) = entry.strip_prefix("priority:") {
                let v: i32 = p.parse().unwrap_or(0);
                if let Some(o) = st.obj_mut(h) { o.set_u32(0x24, v as u32); }
            } else if entry == "wait" {
                crate::backends::wait_worker(h);
            }
        }
    })
}

/// canon 0x007fb230: Bink プレイヤー入替（モデル v007fb230 の実働化）。
/// BinkManager のレイアウト（正典）: cur +0x0c、pending +0x10、saved +0x14、hasSaved +0x18。open の成否は入替後の cur 実体の有無で決める。割当タグ 0x14 のスコープは memctx の push/pop で実体化する。戻り値はモデルの第1要素。
pub fn slot_007fb230(this: usize, _a0: i32, _a1: i32, _a2: i32, _a3: i32, _a4: i32, _a5: i32, a6: bool, _a7: i32, _a8: i32) -> bool {
    with_state(|st| {
        st.memctx.push_scope();
        let h = GameState::handle_of(this);
        let (cur0, pend0, saved0) = st.obj(h).map(|o| (o.u32_at(0x0c), o.u32_at(0x10), o.u32_at(0x14))).unwrap_or((0, 0, 0));
        let opt = |v: u32| if v == 0 { None } else { Some(v as i32) };
        let open_ok = if a6 { cur0 != 0 } else { saved0 != 0 || true };
        let mut log: Vec<String> = Vec::new();
        let (result, cur, saved, pending) =
            fo3_gamebryo_core::reatk_b1_7e0000::m05::v007fb230(a6, opt(cur0), opt(saved0), opt(pend0), open_ok, &mut log);
        if log.iter().any(|s| s == "create") {
            // 生成されたプレイヤーは同関数内で閉じて解放される（正典）。
            let p = st.alloc_obj(ObjKind::Generic, 0x28);
            if let Some(o) = st.obj_mut(p) { o.bytes.clear(); }
        }
        if log.iter().any(|s| s == "free") {
            let closed = if saved0 != 0 && !a6 { saved0 } else { cur0 };
            if let Some(o) = st.obj_mut(closed) {
                o.bytes.clear();
                o.children.clear();
            }
        }
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x0c, cur.map(|v| v as u32).unwrap_or(0));
            o.set_u32(0x14, saved.map(|v| v as u32).unwrap_or(0));
            o.set_u32(0x10, pending.map(|v| v as u32).unwrap_or(0));
            if log.iter().any(|s| s == "restore_saved") { o.set_u8(0x18, 0); }
        }
        st.memctx.pop_scope();
        result
    })
}

/// canon 0x00bc8600: 定数 0x20000 の格納（モデル store_const_8600）。
pub fn slot_00bc8600() {
    with_state(|st| { fo3_gamebryo_core::b137_values::store_const_8600(&mut st.const_8600_slot); })
}

/// canon 0x00bce5f0: 大域スロット対への格納（モデル store_globals_e5f0）。
/// 正典本体は引数を DAT_010692a4/DAT_010692a8 へそのまま格納する。呼出側（WinMain）は DAT_0107a4ec と DAT_0107a3b0 の実体を渡すため、引数が 0 の場合は大域オブジェクトとインターフェース実体のハンドルで補う。
pub fn slot_00bce5f0(a0: u32, a1: u32) {
    with_state(|st| {
        let x = if a0 == 0 { st.globals_obj } else { a0 };
        let y = if a1 == 0 {
            let g = st.globals_obj;
            st.obj(g)
                .and_then(|o| o.children.iter().copied().find(|h| st.obj(*h).map(|c| c.kind == ObjKind::Interface).unwrap_or(false)))
                .unwrap_or(0)
        } else { a1 };
        fo3_gamebryo_core::b137_values::store_globals_e5f0(&mut st.globals_e5f0, x, y);
    })
}

/// canon 0x00491a90: シーン初期化（部分モデル init_scene の配線＋正典補完）。
/// 正典トレース: 文脈ガード 7、DAT_0106fcf4 = DAT_0106fd0c を複写し、それが非零なら描画幅／高さからアスペクトを求め、Scene を生成して位置 (0, 0, 1.00001) を置き、フラスタム（上下 ±0.5、左右 ±aspect×0.5、near 1、far 10000）の右端と上端を DAT_00f4ccc0/c4 へ格納し、Secondary を生成して DAT_0106fd24 へ置き DAT_0106fce8 を 0 にする。文字列代入（DAT_00f60c78 等）の実値は未回収のためセルへの文字列格納は行わない。
pub fn slot_00491a90() {
    with_state(|st| {
        let mut rest = || {
            st.memctx.push_scope();
            let src = gu32(st, 0xd0c);
            gset(st, 0xcf4, src);
            if src != 0 {
                let (mut w, mut hgt) = (gu32(st, 0x40), gu32(st, 0x44));
                if w == 0 || hgt == 0 {
                    w = st.ini.get_i32("Display", "iSize W", 0).max(0) as u32;
                    hgt = st.ini.get_i32("Display", "iSize H", 0).max(0) as u32;
                }
                let aspect = if hgt != 0 { w as f32 / hgt as f32 } else { 0.0 };
                let scene = st.alloc_obj(ObjKind::Generic, 0x120);
                gset(st, 0xcfc, scene);
                if let Some(o) = st.obj_mut(scene) {
                    o.set_f32(0x58, 0.0); o.set_f32(0x5c, 0.0); o.set_f32(0x60, 1.00001);
                }
                gsetf(st, 0xcc0, aspect * 0.5);
                gsetf(st, 0xcc4, 0.5);
                let secondary = st.alloc_obj(ObjKind::Generic, 0x40);
                gset(st, 0xd24, secondary);
                gset(st, 0xce8, 0);
            }
            st.memctx.pop_scope();
        };
        fo3_esm::nw_b108_mid1::init_scene(&mut rest);
    })
}

/// canon 0x006edbe0: フレーム本体（モデル run_frame の実働化）。
/// 実入力は entry::frame_in が実状態から組み立て、返った seam 列は
/// SeamDriver（Phase::Frame）で実スロット・実 OS・実状態へ実行する。
pub fn slot_006edbe0(_this: usize) {
    with_state(|st| {
        let inp = crate::entry::frame_in(st);
        let log = fo3_script::reatk_6e_b1d4::m04::run_frame(&inp, &mut st.frame_state);
        let mut drv = SeamDriver::new(Phase::Frame);
        exec_seams(st, &mut drv, &log);
    })
}
