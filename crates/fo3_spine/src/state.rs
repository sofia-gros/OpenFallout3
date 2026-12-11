//! 実働状態: 本体プロセスの大域状態を実物として保持する層。
//! 正典の大域オブジェクト・シングルトン・メモリ文脈・INI 設定・
//! ユーザパスを、背骨の各スロットが共有する単一の状態に集約する。
//! 値は全て実データ（INI ファイル・OS・起動時の引数）から構築する。

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// INI 設定の実読み取り結果。節→キー→値の写像と型付き取得を提供する。
#[derive(Default, Clone)]
pub struct IniSettings {
    /// 節名（小文字化）→ キー（小文字化）→ 値。
    pub sections: HashMap<String, HashMap<String, String>>,
}

impl IniSettings {
    /// INI 本文を解釈する。正典の INI 形式（節・キー=値・; コメント）に沿う。
    pub fn parse(text: &str) -> Self {
        let mut out = IniSettings::default();
        let mut cur = String::new();
        for line in text.lines() {
            let t = line.trim();
            if t.is_empty() || t.starts_with(';') {
                continue;
            }
            if t.starts_with('[') {
                if let Some(end) = t.find(']') {
                    cur = t[1..end].trim().to_lowercase();
                }
                continue;
            }
            if let Some(eq) = t.find('=') {
                let key = t[..eq].trim().to_lowercase();
                let val = t[eq + 1..].trim().to_string();
                out.sections.entry(cur.clone()).or_default().insert(key, val);
            }
        }
        out
    }

    /// 文字列値を返す（無ければ既定値）。
    pub fn get_str(&self, section: &str, key: &str, default: &str) -> String {
        self.sections
            .get(&section.to_lowercase())
            .and_then(|s| s.get(&key.to_lowercase()))
            .cloned()
            .unwrap_or_else(|| default.to_string())
    }

    /// 整数値を返す（解釈できなければ既定値）。
    pub fn get_i32(&self, section: &str, key: &str, default: i32) -> i32 {
        self.get_str(section, key, "").parse().unwrap_or(default)
    }

    /// 真偽値を返す（1/0・true/false を解釈し、無ければ既定値）。
    pub fn get_bool(&self, section: &str, key: &str, default: bool) -> bool {
        let v = self.get_str(section, key, "");
        match v.to_lowercase().as_str() {
            "1" | "true" => true,
            "0" | "false" => false,
            _ => default,
        }
    }
}

/// ユーザパス群（0x006e4c30 の実出力先）。
#[derive(Default, Clone)]
pub struct UserPaths {
    /// My Games 側の基準フォルダ（大域1）。
    pub global1: String,
    /// セーブ等が置かれるフォルダ（大域2）。
    pub global2: String,
    /// 作業用に複写されたパス。
    pub working: String,
    /// 実行ファイルのあるフォルダ（データ読込の基準）。
    pub exe_dir: String,
}

/// オブジェクトの種別タグ（正典の this が指す実体の分類）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObjKind {
    /// ゲーム大域オブジェクト。
    Globals,
    /// メモリ文脈。
    MemContext,
    /// ファイルオブジェクト。
    FileObject,
    /// インターフェースオブジェクト。
    Interface,
    /// 音響マネージャ。
    AudioManager,
    /// TES オブジェクト。
    Tes,
    /// 汎用（バイト列として保持する実体）。
    Generic,
}

/// this ポインタに対応する実オブジェクト。フィールドは正典レイアウトの
/// バイトオフセットで読み書きする（モデルの Bag と同じ規約）。
#[derive(Clone)]
pub struct Object {
    /// 種別。
    pub kind: ObjKind,
    /// フィールドのバイト列（オフセットは正典レイアウト準拠）。
    pub bytes: Vec<u8>,
    /// 文字列フィールドの保持（パス・名前等）。
    pub text: String,
    /// 子オブジェクトへのハンドル列。
    pub children: Vec<u32>,
}

impl Object {
    /// 指定サイズでゼロ初期化して作る。
    pub fn new(kind: ObjKind, size: usize) -> Self {
        Object { kind, bytes: vec![0; size], text: String::new(), children: Vec::new() }
    }

    fn ensure(&mut self, off: usize, n: usize) {
        if self.bytes.len() < off + n {
            self.bytes.resize(off + n, 0);
        }
    }

    /// u32 フィールドを読む（範囲外は 0）。
    pub fn u32_at(&self, off: usize) -> u32 {
        let mut b = [0u8; 4];
        if off + 4 <= self.bytes.len() {
            b.copy_from_slice(&self.bytes[off..off + 4]);
        }
        u32::from_le_bytes(b)
    }

    /// u32 フィールドを書く。
    pub fn set_u32(&mut self, off: usize, v: u32) {
        self.ensure(off, 4);
        self.bytes[off..off + 4].copy_from_slice(&v.to_le_bytes());
    }

    /// f32 フィールドを読む。
    pub fn f32_at(&self, off: usize) -> f32 {
        f32::from_bits(self.u32_at(off))
    }

    /// f32 フィールドを書く。
    pub fn set_f32(&mut self, off: usize, v: f32) {
        self.set_u32(off, v.to_bits());
    }

    /// u8 フィールドを読む。
    pub fn u8_at(&self, off: usize) -> u8 {
        self.bytes.get(off).copied().unwrap_or(0)
    }

    /// u8 フィールドを書く。
    pub fn set_u8(&mut self, off: usize, v: u8) {
        self.ensure(off, 1);
        self.bytes[off] = v;
    }
}

/// メモリ文脈: 割当ハンドルの発行とスコープの入れ子を実物で管理する。
#[derive(Default)]
pub struct MemCtx {
    /// 次に発行する割当ハンドル。
    pub next_handle: u32,
    /// 生存中の割当（ハンドル→サイズ）。
    pub live: HashMap<u32, u32>,
    /// スコープ深さ（memctx seam の push/pop に対応）。
    pub scope_depth: u32,
}

impl MemCtx {
    /// 割当を行い、新しいハンドルを返す（0x005cc010 の割当 seam の実体）。
    pub fn alloc(&mut self, size: u32) -> u32 {
        self.next_handle += 1;
        let h = self.next_handle;
        self.live.insert(h, size);
        h
    }

    /// 割当を解放する。
    pub fn free(&mut self, handle: u32) {
        self.live.remove(&handle);
    }

    /// スコープへ入る。
    pub fn push_scope(&mut self) {
        self.scope_depth += 1;
    }

    /// スコープから出る。
    pub fn pop_scope(&mut self) {
        self.scope_depth = self.scope_depth.saturating_sub(1);
    }
}

/// 本体の実働状態全体。
pub struct GameState {
    /// プロセスのインスタンスハンドル。
    pub hinstance: usize,
    /// 主ウィンドウのハンドル（0 = 未生成）。
    pub hwnd: usize,
    /// プロセッサ数（OS から取得した実値）。
    pub processors: u32,
    /// 終了要求フラグ（大域オブジェクト上の終了判定 0x005dc960 が読む対象）。
    pub quit_requested: bool,
    /// 実行中フラグ（起動列で立て、終了列で落とす）。
    pub running: bool,
    /// 自ウィンドウが前面かどうか。
    pub foreground: bool,
    /// カーソル表示状態。
    pub cursor_visible: bool,
    /// 全画面かどうか（INI 由来）。
    pub fullscreen: bool,
    /// INI 設定（FALLOUT.INI と FalloutPrefs.ini の実読み取り）。
    pub ini: IniSettings,
    /// ユーザパス群。
    pub paths: UserPaths,
    /// 生成済みコードの実働環境。
    pub env: fo3_generated::Env,
    /// this ハンドル（添字+1、0 は null）に対応する実オブジェクト群。
    pub objects: Vec<Object>,
    /// 大域オブジェクトのハンドル。
    pub globals_obj: u32,
    /// 音響の大域カウンタ（0x006e9720 のモデルが読み書きする）。
    pub global_a304: u32,
    /// 0x006ecb50 シングルトンのセル（Env オブジェクト番号、None は未生成）。
    pub singleton_6ecb50: Option<u32>,
    /// 0x00bc8600 が定数を書く大域スロット。
    pub const_8600_slot: u32,
    /// 0x00bce5f0 が書く大域スロット対。
    pub globals_e5f0: [u32; 2],
    /// 描画フラグワード（0x006e9ba0 の成果）。
    pub render_flag_word: u32,
    /// 描画大域（0x006e9ba0 の状態部）。
    pub render_globals: fo3_script::reatk_6e_b1c2::m06::RenderGlobals,
    /// 音響システムの実状態（生成後に保持）。
    pub audio: Option<fo3_script::reatk_6e_b1d::m01::AudioSystem>,
    /// フレーム本体の可変状態（0x006edbe0 のモデル状態）。
    pub frame_state: fo3_script::reatk_6e_b1d4::m04::FrameState,
    /// メッセージループの可変状態（0x006ee300 後半のモデル状態）。
    pub loop_state: fo3_script::reatk_6e_b1d4::m08::LoopState,
    /// メモリ文脈。
    pub memctx: MemCtx,
    /// テキスト代入の受け口（0x004a0370 の出力先）。
    pub text_sink: fo3_esm::wv_f4a_g1::TextSink,
    /// 対リスト（0x006e8670/0x006e8740 が除去する entries/paired）。
    pub paired_entries: Vec<u32>,
    /// 対リストの相方。
    pub paired_second: Vec<u32>,
    /// マネージャ実在フラグ（0x0058ee80 の ensure 対象）。
    pub manager_present: bool,
    /// 大域参照の実在フラグ（0x0069d7d0 の解放対象）。
    pub global_ref_present: bool,
    /// 世代カウンタ（オブジェクト生成の通し番号）。
    pub generation: u32,
}

impl GameState {
    /// 起動直後の状態を作る。env は実働用に新規生成する。
    pub fn new() -> Self {
        GameState {
            hinstance: 0,
            hwnd: 0,
            processors: 1,
            quit_requested: false,
            running: false,
            foreground: true,
            cursor_visible: true,
            fullscreen: false,
            ini: IniSettings::default(),
            paths: UserPaths::default(),
            env: fo3_generated::Env::new(),
            objects: Vec::new(),
            globals_obj: 0,
            global_a304: 0,
            singleton_6ecb50: None,
            const_8600_slot: 0,
            globals_e5f0: [0; 2],
            render_flag_word: 0,
            render_globals: fo3_script::reatk_6e_b1c2::m06::RenderGlobals {
                f0: 0.0,
                camera: 0,
                b48: 0,
                flag_a70: 0,
            },
            audio: None,
            frame_state: fo3_script::reatk_6e_b1d4::m04::FrameState::default(),
            loop_state: fo3_script::reatk_6e_b1d4::m08::LoopState::default(),
            memctx: MemCtx::default(),
            text_sink: fo3_esm::wv_f4a_g1::TextSink { assigned: Vec::new() },
            paired_entries: Vec::new(),
            paired_second: Vec::new(),
            manager_present: false,
            global_ref_present: false,
            generation: 0,
        }
    }

    /// オブジェクトを確保し、ハンドル（添字+1）を返す。
    pub fn alloc_obj(&mut self, kind: ObjKind, size: usize) -> u32 {
        self.objects.push(Object::new(kind, size));
        self.objects.len() as u32
    }

    /// ハンドルからオブジェクトを引く（0 や範囲外は None）。
    pub fn obj(&self, handle: u32) -> Option<&Object> {
        if handle == 0 {
            return None;
        }
        self.objects.get((handle - 1) as usize)
    }

    /// ハンドルからオブジェクトを可変で引く。
    pub fn obj_mut(&mut self, handle: u32) -> Option<&mut Object> {
        if handle == 0 {
            return None;
        }
        self.objects.get_mut((handle - 1) as usize)
    }

    /// usize 形の this をハンドルへ読み替える（背骨の呼出規約）。
    pub fn handle_of(this: usize) -> u32 {
        this as u32
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

/// プロセス全体で共有する実働状態。
pub static STATE: OnceLock<Mutex<GameState>> = OnceLock::new();

thread_local! {
    /// 駆動中のスレッドに束ねられた状態ポインタ（0 は未束縛）。
    /// entry が駆動の間だけ束ね、スロットやウィンドウ手続きは
    /// ロックを介さず同じ実体へ届く（メッセージ送出も同一スレッド）。
    static CURRENT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 状態を初期化する（entry が一度だけ呼ぶ）。
pub fn init_state(st: GameState) {
    let _ = STATE.set(Mutex::new(st));
}

/// 駆動スレッドへ状態を束ねる（entry の駆動区間の間だけ呼ぶ）。
pub fn bind_current(st: &mut GameState) {
    CURRENT.with(|c| c.set(st as *mut GameState as usize));
}

/// 束縛を解く。
pub fn unbind_current() {
    CURRENT.with(|c| c.set(0));
}

/// 状態を使う。束縛中のスレッドではその実体へ直接届き、それ以外では
/// 大域ロックを介する。
pub fn with_state<R>(f: impl FnOnce(&mut GameState) -> R) -> R {
    let ptr = CURRENT.with(|c| c.get());
    if ptr != 0 {
        let st = unsafe { &mut *(ptr as *mut GameState) };
        return f(st);
    }
    let m = STATE.get().expect("GameState は entry で初期化される");
    let mut g = m.lock().expect("GameState ロック");
    f(&mut g)
}
