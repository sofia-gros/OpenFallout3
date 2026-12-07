//! 第一群その7: メニュー状態機械・文字列追記・音解放・乱数効果等の本体群。

/// メニュー状態機械の入力 seam（各要素の準備状態とフラグ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuState {
    pub present: bool,
    pub first_ready: bool,
    pub download_ready: bool,
    pub flag12: bool,
    pub third_ready: bool,
    pub second_ready: bool,
    pub index_ready: bool,
    pub flag8: bool,
    pub helper_ready: bool,
    pub first_flag_ready: bool,
    pub flag18: bool,
    pub flag1: bool,
    pub flag2: bool,
}

/// 0x006809b0: メニューが存在し先頭要素が準備完了のときだけ動く状態機械。
/// 2つのクリアとタイル消灯の後、ダウンロード系→3番目→2番目→索引→補助→
/// 先頭フラグ→フラグ18 の優先順で分岐し、どれにも入らなければ末尾処理を行う。
/// 手順は log seam に記録する。gate は外部判定 seam の結果。
pub fn menu_state_machine(state: &mut MenuState, gate: bool, log: &mut dyn FnMut(&'static str)) {
    if !state.present || !state.first_ready {
        return;
    }
    log("clear20000");
    log("clear200000");
    log("tile_zero");
    if state.download_ready || state.flag12 {
        log("refresh_download");
        log("leave");
        return;
    } else if state.third_ready {
        log("third_clear");
        log("post7");
        if state.helper_ready {
            log("set40000");
            return;
        }
    } else if state.second_ready {
        log("post1");
        log("second_clear");
    } else if state.index_ready {
        if state.flag8 {
            log("msg");
        }
        log("post14");
        log("index_clear");
    } else if state.helper_ready {
        log("highlight");
        log("helper_anim");
        log("helper_clear");
        log("post6");
    } else if state.first_flag_ready {
        if gate && !state.flag2 {
            log("action1");
        }
        return;
    } else if state.flag18 {
        return;
    }
    log("tail_first_on");
    log("tail_first_anim");
    log("post5");
    if state.flag1 {
        log("leave2");
        log("clear2");
    }
}

/// 終端 0 を含むバイト列を持つ文字列バッファ seam。
#[derive(Clone, Debug, PartialEq)]
pub struct TextBuf {
    pub data: Option<Vec<u8>>,
    pub cap: usize,
}

impl TextBuf {
    /// 終端を除いた長さ。
    pub fn len(&self) -> usize {
        match &self.data {
            Some(bytes) => bytes.len().saturating_sub(1),
            None => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// 0x00684eb0: 相手にデータがあれば追記する。自データが無ければ相手を代入し、
/// ある場合は容量不足なら拡張 seam を呼び、相手の内容（終端含む）を連結する。
/// 長さ上限は呼び出し側の格納形（別途 0xffff で丸める seam 契約）。
pub fn text_append(target: &mut TextBuf, other: &TextBuf, grow: &mut dyn FnMut(usize)) {
    let Some(other_bytes) = &other.data else {
        return;
    };
    if target.data.is_some() {
        let total = target.len() + other.len();
        if total > target.cap {
            grow(total);
            target.cap = total;
        }
        let bytes = target.data.as_mut().unwrap();
        bytes.pop(); // 終端を外して連結し直す
        bytes.extend_from_slice(other_bytes);
    } else {
        target.data = Some(other_bytes.clone());
        target.cap = other.cap;
    }
}

/// 音バンクの状態（再生中フラグ15・音A16・音B15）。
#[derive(Clone, Debug, PartialEq)]
pub struct SoundBank {
    pub playing: [bool; 15],
    pub a: [u32; 16],
    pub b: [u32; 15],
}

/// 0x0069e430: 15 要素について再生中フラグを落とし、ハンドル 0 で A・B の順に解放する。
pub fn release_sounds(bank: &mut SoundBank, release: &mut dyn FnMut(u32, i32)) {
    for i in 0..15 {
        bank.playing[i] = false;
        let handle = 0;
        release(bank.a[i], handle);
        release(bank.b[i], handle);
    }
}

/// 0x0068ce90: コード 1 のときだけ、大域文字列の設定、対象タイルへの表示と
/// 対象の後処理＋消去を行う。それ以外のコードでは何もしない。
pub fn handle_code(code: i32, target: &mut Option<u32>, log: &mut dyn FnMut(&'static str)) {
    if code == 1 {
        log("set_text");
        if target.is_some() {
            log("tile");
            log("close");
            *target = None;
        }
    }
}

/// 0x00697410: 乱数 seam を [0,1) へ写し、2つの帯に応じて効果を選び、
/// 最後に常時効果を呼ぶ。
pub fn random_effect(rnd: u32, band1: f32, band2: f32, log: &mut dyn FnMut(&'static str)) {
    // 正典: 定数は double リテラル。積は double で計算してから float へ丸める
    let r = ((rnd as f32) as f64 * 2.3283064365386963e-10) as f32;
    if r < band1 {
        log("fade_a");
    }
    if r >= band1 && r < band1 + band2 {
        log("fade_b");
    }
    log("always");
}

/// 種別走査の項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindItem {
    pub kind: i32,
    pub enabled: bool,
}

/// 0x00684cd0: 鎖を辿り種別 10 かつ有効な項目があれば 10 を返す。無ければ
/// (最大−現在)/最大 ×倍率 seam を整数化し、0..4 に丸めて返す。
pub fn scan_kind_ratio(nodes: &[Option<KindItem>], maximum: f32, current: f64, scale: f64) -> i32 {
    for node in nodes {
        match node {
            Some(item) => {
                if item.kind == 10 && item.enabled {
                    return 10;
                }
            }
            None => break,
        }
    }
    // 正典: 現在値は double 戻り。float 化せず double のまま引いてから float へ格納する
    let difference = ((maximum as f64) - current) as f32;
    let result = ((difference / maximum) as f64 * scale) as i32;
    if result < 0 {
        0
    } else if result > 4 {
        4
    } else {
        result
    }
}
