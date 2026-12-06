//! B129 下書き (a): ファイルシーク・ラジオ状態グローバル・音量計算のモデル。
//!
//! 原典 staging ブロック 0x006c0000 台の行のうち、状態構造体と
//! 名前付きシーム (未同定の呼び先・定数) で計算トレースを分離できる
//! ものを集めた。シームは引数として受け取り、呼び出し順序と回数は
//! トレースどおりに保つ。

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// シーク可能なストリームのシーム。
pub trait SeekStream {
    /// 開いているか。
    fn is_open(&self) -> bool;
    /// 位置設定シーム (位置, モード定数)。
    fn seek_to(&mut self, pos: u32, mode: u32);
}

/// 原典 0x006c0a50: ファイルシーク。範囲外・未 open では 1 を返す。
pub struct SeekFile<'a> {
    /// 全体サイズ。
    pub size: i64,
    /// 現在位置。
    pub position: i64,
    /// 背後のストリーム (シーム)。
    pub stream: Option<&'a mut dyn SeekStream>,
}

impl<'a> SeekFile<'a> {
    /// pos が負・サイズ超過・ストリーム無し/未 open なら 1。
    /// 正常時は position を更新しシームを呼んで 0 を返す。
    pub fn seek(&mut self, pos: i64, seek_mode: u32) -> i32 {
        if pos < 0 || pos > self.size {
            return 1;
        }
        let stream = match self.stream.as_mut() {
            Some(s) if s.is_open() => s,
            _ => return 1,
        };
        self.position = pos;
        stream.seek_to(pos as u32, seek_mode);
        0
    }
}

/// 原典 0x006c0cf0: 負値補正つき除算結果を格納し、入力をそのまま返す。
/// 加算定数・除算定数は未同定のためシーム引数とする。
pub fn adjust_and_store(param: i32, add_const: i32, divisor: i32, store: &mut i32) -> i32 {
    let mut val = param;
    if param < 0 {
        val += add_const;
    }
    *store = val / divisor;
    param
}

/// ラジオ状態グローバルのモデル (原典 0x006c0da0 / 0x006c31e0 / 0x006c0d10)。
pub struct RadioGlobals {
    /// フラグ DWORD。
    pub flags: u32,
    /// 終了フラグ。
    pub shutdown: bool,
    /// モード値。
    pub mode: i32,
    /// 補助フィールド。
    pub field44: i32,
    /// 状態オブジェクトの有無。
    pub state_present: bool,
    /// 格納済み有効フラグ。
    pub stored_enabled: bool,
}

/// 0x006c0d10 が使う外部作用のシーム集合。
pub struct RadioSeams<'a> {
    /// リセット呼び出し。
    pub on_reset: &'a mut dyn FnMut(),
    /// モード設定呼び出し (9, 0, 0)。
    pub on_set_mode: &'a mut dyn FnMut(i32, i32, i32),
    /// タイマ A の停止呼び出し 2 種 (順に呼ぶ)。
    pub timer_a: &'a mut dyn FnMut(u8),
    /// タイマ B の停止呼び出し 2 種 (順に呼ぶ)。
    pub timer_b: &'a mut dyn FnMut(u8),
    /// 状態再構築呼び出し (0x006c31e0 用)。
    pub on_refresh: &'a mut dyn FnMut(),
}

impl RadioGlobals {
    /// 原典 0x006c0da0: ビット 0 を落としビット 1 を立てる。
    pub fn mark_flag_a(&mut self) {
        self.flags = (self.flags & !1u32) | 2u32;
    }

    /// 原典 0x006c31e0: ビット 1 を落としビット 0 を立て、
    /// 状態があれば再構築シームを呼ぶ。
    pub fn mark_flag_b(&mut self, seams: &mut RadioSeams) {
        self.flags = (self.flags & !2u32) | 1u32;
        if self.state_present {
            (seams.on_refresh)();
        }
    }

    /// 原典 0x006c0d10: 有効/無効の切替。終了時は false を返し何もしない。
    pub fn set_enabled(&mut self, value: bool, seams: &mut RadioSeams) -> bool {
        if self.shutdown {
            return false;
        }
        if value {
            (seams.on_reset)();
            (seams.on_set_mode)(9, 0, 0);
        } else {
            if self.mode == 9 {
                self.mode = 0;
                (seams.on_reset)();
                self.field44 = 0;
            }
            (seams.timer_a)(0);
            (seams.timer_a)(1);
            self.state_present = false;
            (seams.timer_b)(0);
            (seams.timer_b)(1);
        }
        self.stored_enabled = value;
        value
    }
}

/// ラジオ受信状態 (原典 0x006c0dc0 の音量計算)。
pub struct RadioState {
    /// レベル値 (パーセント)。
    pub level: i32,
}

/// 原典 0x006c0dc0: 音量。状態が無ければ 0.0。
/// 冪関数はシーム、係数とその有効フラグも引数で受ける。
pub fn radio_volume(
    state: Option<&RadioState>,
    pow_seam: &dyn Fn(f32, f32) -> f32,
    factor_enabled: bool,
    factor: f32,
) -> f32 {
    let state = match state {
        None => return 0.0,
        Some(s) => s,
    };
    let mut value = state.level as f32 / 100.0;
    value = pow_seam(value, 0.75);
    if factor_enabled {
        value = factor * value;
    }
    value.max(0.0).min(1.0)
}

/// 原典 0x006c1200: 検索結果のビット 5 を返す。終了時は false。
pub fn lookup_flag_bit5(
    shutdown: bool,
    arg_key: Token,
    lookup: &dyn Fn(Token) -> Option<u32>,
) -> bool {
    if shutdown {
        return false;
    }
    let mut value = false;
    if let Some(flags) = lookup(arg_key) {
        value = ((flags >> 5) & 1) != 0;
    }
    value
}

/// センチネル終端つきノード列の要素。
#[derive(Clone, Copy, Default)]
pub struct KeyNode {
    /// 後続があるか。
    pub has_next: bool,
    /// 要素 (キー, 値トークン)。センチネルは None。
    pub item: Option<(i32, Token)>,
}

/// 原典 0x006c1050: キーで要素を探す。最初に一致した要素トークンを返す。
pub fn find_by_key(nodes: &[KeyNode], key: i32) -> Token {
    let mut result: Token = 0;
    let mut found = false;
    let mut idx = 0usize;
    loop {
        let node = match nodes.get(idx) {
            Some(n) => *n,
            None => break,
        };
        if !node.has_next && node.item.is_none() {
            break;
        }
        if found {
            break;
        }
        if let Some((k, tok)) = node.item {
            if key == k {
                result = tok;
                found = true;
            }
        }
        idx += 1;
        if idx >= nodes.len() {
            break;
        }
    }
    result
}

/// 原典 0x006c1090: 適格な対象の状態を止める。
/// 適格判定・タイマ停止はシーム。
pub fn stop_state_for(
    actor_key: i32,
    eligible: &dyn Fn(i32) -> bool,
    nodes: &[KeyNode],
    states: &mut [(Token, bool, Token)],
    timer_stop: &mut dyn FnMut(u8),
) {
    if eligible(actor_key) {
        let tok = find_by_key(nodes, actor_key);
        if tok != 0 {
            if let Some(entry) = states.iter_mut().find(|e| e.0 == tok) {
                timer_stop(0);
                timer_stop(1);
                entry.1 = false;
                entry.2 = 0;
            }
        }
    }
}

/// 読み取りストリームのシーム (原典 0x006c0c00)。
pub trait ReadStream {
    /// 読み取り可能フラグ。
    fn readable(&self) -> bool;
    /// 読み取りシーム (バッファ識別子, サイズ, フラグ, 固定値 1)。読んだ量を返す。
    fn read_into(&mut self, buffer: i32, size: u32, flag: &mut u8, fixed: i32) -> u32;
    /// 読み取り位置を進める。
    fn advance(&mut self, amount: u32);
}

/// 原典 0x006c0c00: 残量で頭打ちした件数を数えつつ読み取る所有者。
pub struct BufferedReader<'a> {
    /// 背後のストリーム。
    pub stream: Option<&'a mut dyn ReadStream>,
    /// 容量。
    pub capacity: u32,
    /// 現在位置。
    pub position: u32,
}

impl<'a> BufferedReader<'a> {
    /// 読めない場合は 1。読めた場合は 0 で out に読んだ量を書く。
    /// シームへ渡すサイズは頭打ち前の元のサイズである点に注意。
    pub fn read(&mut self, buffer: i32, size: u32, out: &mut u32) -> i32 {
        let stream = match self.stream.as_mut() {
            Some(s) if s.readable() => s,
            _ => return 1,
        };
        let count = if self.position + size > self.capacity {
            self.capacity - self.position
        } else {
            size
        };
        let mut flag: u8 = 1;
        let r = stream.read_into(buffer, size, &mut flag, 1);
        stream.advance(r);
        *out = r;
        self.position += count;
        0
    }
}

/// 原典 0x006c0ac0: 対象が有効な時だけ値取得シームを呼び、結果を保持する。
pub struct CachedValue {
    /// 対象の有効フラグ (対象が無い場合は None)。
    pub target_flag: Option<u32>,
    /// 保持値。
    pub cached: u64,
}

impl CachedValue {
    /// 対象が存在し有効フラグが 0 でなければ取得して保持・出力する。
    pub fn fetch(&mut self, out: &mut u64, get_value: &dyn Fn() -> u64) -> u64 {
        if let Some(flag) = self.target_flag {
            if flag != 0 {
                let value = get_value();
                self.cached = value;
                *out = self.cached;
                return self.cached;
            }
        }
        *out = 0;
        0
    }
}

