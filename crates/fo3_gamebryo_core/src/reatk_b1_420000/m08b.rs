//! m08b: モード付きコンストラクタ・キューファイル読み込み・参照ペア・
//! 出力解放判定の下書き。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m08b.rs

// ================= 0x00426c60 =================

/// モード付きコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModeCtor {
    /// 基底へ渡した引数 b。
    pub base_arg: i32,
    /// +0x34 の種別。
    pub field_34: i32,
}

impl ModeCtor {
    /// コンストラクタ（0x00426c60）。
    ///
    /// トレース: 基底を b で初期化し、+0x34 へ種別を書く。名前設定
    /// （シーム、a）を呼び、種別でモードを決めて（0→1、1→0、2→3、
    /// その他→8）値設定（シーム）を呼ぶ。
    pub fn new(a: i32, b: i32, kind: i32, event: &mut dyn FnMut(&'static str, i32)) -> Self {
        let obj = ModeCtor { base_arg: b, field_34: kind };
        event("set_name", a);
        let mode = match kind {
            0 => 1,
            1 => 0,
            2 => 3,
            _ => 8,
        };
        event("set_value", mode);
        obj
    }
}

// ================= 0x00426e30 =================

/// キューファイル読み込み対象。
#[derive(Clone, Debug, Default)]
pub struct QueuedFileLoad {
    /// 名前。
    pub name: String,
    /// 読み込み優先度。
    pub priority: i32,
    /// メモリ文脈 id。
    pub context: u32,
    /// 読み込み済みファイル id。
    pub loaded_file: u32,
}

/// キューファイルの読み込み（0x00426e30）。
///
/// トレース: 文脈（シーム）を作り、管理者へ読み込み済みを問い合わせ
/// （シーム、名前）、あればそれを保持して戻る。無ければファイルを開き
/// （シーム、優先度と 0xffff）、開けたら登録オブジェクトを生成
/// （シーム、名前とファイル）して保持し、開けなければエラー報告
/// （シーム、名前）する。
pub fn queued_file_load(
    obj: &mut QueuedFileLoad,
    event: &mut dyn FnMut(&'static str, u32),
    get_loaded: &mut dyn FnMut(&str) -> u32,
    open_file: &mut dyn FnMut(i32, u32) -> u32,
    create_obj: &mut dyn FnMut(&str, u32) -> u32,
) {
    event("context", obj.context);
    event("get_loaded", 0);
    let loaded = get_loaded(&obj.name);
    if loaded != 0 {
        obj.loaded_file = loaded;
        return;
    }
    event("open", 0);
    let file = open_file(obj.priority, 0xffff);
    if file != 0 {
        obj.loaded_file = create_obj(&obj.name, file);
        event("create", obj.loaded_file);
    } else {
        event("error", 0);
    }
}

// ================= 0x00427050 =================

/// 参照ペアのコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairRefCtor {
    /// 基底の第 1 引数。
    pub base_first: i32,
    /// 基底の第 2 引数。
    pub base_second: i32,
    /// 保持する a。
    pub a: u32,
    /// 保持する b。
    pub b: u32,
}

impl PairRefCtor {
    /// コンストラクタ（0x00427050）: 基底を (0, 5) で初期化し、a と b を保持する。
    pub fn new(a: u32, b: u32) -> Self {
        PairRefCtor { base_first: 0, base_second: 5, a, b }
    }
}

// ================= 0x00427160 =================

/// 出力オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OutObj {
    /// +0x0C。
    pub f0c: i32,
    /// +0x10。
    pub f10: i32,
}

/// 出力保持者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReleaseOutOwner {
    /// +0x2C のバイト。
    pub unk2c: u8,
}

/// 出力オブジェクトの解放判定（0x00427160）。
///
/// トレース: ソースへ照会（シーム）し、失敗すれば戻る。出力の +0x10
/// が正なら 1 減らす。大域（シームのワード）が存在し、そのビット 1
/// が立っていれば +0x2C へ 1 を書いて戻る。a2 が偽なら戻る。出力の
/// +0x0C と +0x10 の合計が 0 でなければ戻る。ソースへ通知（シーム）
/// し、出力を破棄・解放（シーム）する。
pub fn release_out(
    owner: &mut ReleaseOutOwner,
    outs: &mut Vec<OutObj>,
    a1: i32,
    a2: bool,
    global_word: Option<u32>,
    event: &mut dyn FnMut(&'static str, u32),
    query: &mut dyn FnMut(i32) -> Option<u32>,
) {
    let out_id = match query(a1) {
        Some(id) => id,
        None => return,
    };
    let oi = (out_id - 1) as usize;
    if outs[oi].f10 > 0 {
        outs[oi].f10 -= 1;
    }
    if let Some(word) = global_word {
        if ((word >> 1) & 1) != 0 {
            owner.unk2c = 1;
            return;
        }
    }
    if !a2 {
        return;
    }
    if outs[oi].f0c + outs[oi].f10 != 0 {
        return;
    }
    event("v05", a1 as u32);
    event("destroy", out_id);
    event("free", out_id);
}
