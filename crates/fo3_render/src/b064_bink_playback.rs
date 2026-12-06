//! 動画再生（Bink 系）ファイルと再生管理の下書き。
//!
//! 再生デバイスへの作用は名前つきシームとして分離し、条件分岐・
//! 代入順序・数値計算は台帳トレース通りに実装する。

/// 再生ファイルのサイズ情報。
#[derive(Debug, Clone, Copy, Default)]
pub struct PlaybackSize {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
}

/// 再生ファイルの状態。
#[derive(Debug, Default)]
pub struct PlaybackFile {
    /// サイズ情報（未解決なら None）。
    pub size: Option<PlaybackSize>,
    /// レンダラ識別子。
    pub renderer: i32,
    /// テクスチャ倍率。
    pub texture_scale: f32,
    /// 幅倍率。
    pub width_scale: f32,
    /// 高さ倍率。
    pub height_scale: f32,
    /// テクスチャ集合（未確保なら None）。
    pub textures: Option<u32>,
    /// フェードインデックス。
    pub fade_index: i32,
}

/// 再生管理シーム。
pub trait PlaybackManager {
    /// レンダラを得る。
    fn renderer(&mut self) -> i32;
    /// フレームレート倍率を得る。
    fn frame_rate(&mut self, w: u32, h: u32, looping: bool) -> f32;
    /// 幅倍率を得る。
    fn width_scale(&mut self, tex: f32, w: u32, looping: bool) -> f32;
    /// 高さ倍率を得る。
    fn height_scale(&mut self, tex: f32, h: u32, looping: bool) -> f32;
    /// 再生テクスチャを確保する。
    fn create_textures(&mut self, renderer: i32, w: u32, h: u32) -> Option<u32>;
    /// 警告を出す。
    fn warn(&mut self, name: &str);
}

/// 再生の初期化。
/// サイズ未解決で名前検索シームも失敗すれば false。倍率を順に取得し、
/// テクスチャ確保に失敗すれば（quiet でなければ警告し）フェード
/// インデックスを 0 にして false、成功すれば true を返す。
pub fn init_playback(
    file: &mut PlaybackFile,
    name: &str,
    quiet: bool,
    looping: bool,
    find: &mut dyn FnMut(&str) -> Option<PlaybackSize>,
    mgr: &mut dyn PlaybackManager,
) -> bool {
    if file.size.is_none() {
        match find(name) {
            Some(s) => file.size = Some(s),
            None => return false,
        }
    }
    let size = file.size.unwrap();
    file.renderer = mgr.renderer();
    file.texture_scale = mgr.frame_rate(size.width, size.height, looping);
    file.width_scale = mgr.width_scale(file.texture_scale, size.width, looping);
    file.height_scale = mgr.height_scale(file.texture_scale, size.height, looping);
    match mgr.create_textures(file.renderer, size.width, size.height) {
        None => {
            if !quiet {
                mgr.warn(name);
            }
            file.fade_index = 0;
            false
        }
        Some(t) => {
            file.textures = Some(t);
            true
        }
    }
}

/// 再生ファイルの後片付け対象。
#[derive(Debug, Default)]
pub struct CleanupFile {
    /// 動画ハンドル（0 で無し）。
    pub movie: usize,
    /// インタフェース列（0 で無し）。
    pub interfaces: usize,
    /// 閉じたかどうか。
    pub closed_movie: bool,
    /// 解放したかどうか。
    pub released_interfaces: bool,
    /// 基本初期化が呼ばれたか。
    pub reset_done: bool,
}

impl CleanupFile {
    /// ハンドルがあれば閉じ、列があれば解放し、最後に基本初期化を行う。
    pub fn cleanup(&mut self) {
        if self.movie != 0 {
            self.closed_movie = true;
        }
        if self.interfaces != 0 {
            self.released_interfaces = true;
        }
        self.reset_fields();
    }
    /// 基本フィールド初期化：ポインタ類を 0、倍率 f を 1.0、
    /// g と h を 0.0、真偽 j を false にする。
    pub fn reset_fields(&mut self) {
        self.reset_done = true;
    }
}

/// 基本フィールド集合（初期化専用）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BasicFields {
    /// フィールド a。
    pub a: i32,
    /// フィールド b。
    pub b: i32,
    /// フィールド c。
    pub c: i32,
    /// フィールド d。
    pub d: i32,
    /// フィールド e。
    pub e: i32,
    /// フィールド f（1.0 で初期化）。
    pub f: f32,
    /// フィールド g（0.0 で初期化）。
    pub g: f32,
    /// フィールド h（0.0 で初期化）。
    pub h: f32,
    /// フィールド i。
    pub i: i32,
    /// フィールド j（false で初期化）。
    pub j: bool,
}

impl BasicFields {
    /// 規定値で初期化する。
    pub fn reset() -> Self {
        Self { a: 0, b: 0, c: 0, d: 0, e: 0, f: 1.0, g: 0.0, h: 0.0, i: 0, j: false }
    }
}

/// サウンドシステムの有効化：有効の場合だけ登録シームを呼ぶ。
pub fn enable_sound_system(enable: bool, register: &mut dyn FnMut()) {
    if enable {
        register();
    }
}

/// メッセージ処理の継続判定。
/// キューが尽きるまでメッセージを翻訳・配送し、その後中断フラグが
/// 立っていれば false、そうでなければ true を返す。
pub fn pump_messages_until_empty(
    next_message: &mut dyn FnMut() -> bool,
    translate: &mut dyn FnMut(),
    dispatch: &mut dyn FnMut(),
    interrupted: bool,
) -> bool {
    while next_message() {
        translate();
        dispatch();
    }
    !interrupted
}

/// フレームデコード：フレーム処理シームを呼んだ後、タイルが続く間
/// コピーシームと効果シームを繰り返す。最後のコピー結果が
/// 非 0 かどうかを返す（初期値は 1 なので、タイルが無ければ true）。
pub fn decode_frame(
    do_frame: &mut dyn FnMut(),
    lock_next_tile: &mut dyn FnMut() -> Option<i32>,
    copy_rect: &mut dyn FnMut(i32) -> i32,
    apply_effect: &mut dyn FnMut(),
) -> bool {
    let mut result2 = 1i32;
    do_frame();
    while let Some(tile) = lock_next_tile() {
        result2 = copy_rect(tile);
        apply_effect();
    }
    result2 != 0
}

/// 初期化して状態を整える対象。
#[derive(Debug, Default)]
pub struct InitChecked {
    /// 状態値（+0x20）。
    pub state: i32,
    /// 有効フラグ（+0x24）。
    pub active: u8,
}

impl InitChecked {
    /// 状態を 2、有効を 1 にして初期化シームを呼び、結果にかかわらず
    /// 有効を 0 に戻す。成功すれば 1、失敗すれば 0 を返す。
    pub fn init_and_check(&mut self, init: &mut dyn FnMut() -> bool) -> u8 {
        self.state = 2;
        self.active = 1;
        let ok = init();
        self.active = 0;
        if ok { 1 } else { 0 }
    }
}

/// 一時停止の解除：保持ハンドルへ解除シームを呼ぶ。
pub fn unpause(handle: usize, seam: &mut dyn FnMut(usize, i32)) {
    seam(handle, 0);
}

/// 子オブジェクトを持つ所有者。
#[derive(Debug, Default)]
pub struct ChildOwner {
    /// 子（None で無し）。
    pub child: Option<i32>,
    /// 子の後片付けが呼ばれたか。
    pub child_cleaned: bool,
    /// 自身の後片付けが呼ばれたか。
    pub self_cleaned: bool,
}

impl ChildOwner {
    /// 子があれば取り出して後片付けし、保持を消してから自身の後片付けを行う。
    pub fn cleanup_with_child(&mut self) {
        if self.child.is_some() {
            let _taken = self.child.take();
            self.child_cleaned = true;
        }
        self.self_cleaned = true;
    }
}

/// フラグ設定だけを行う。
pub fn set_flag_21(flags: &mut [u8]) {
    flags[0x21] = 1;
}

/// ジョブ完了待ち：保持値があり、かつ子が無いか子の処理中フラグが
/// 非 0 の間、待機シームを繰り返す。
pub fn wait_for_job(
    has_job: &dyn Fn() -> bool,
    child_busy: &dyn Fn() -> Option<bool>,
    sleep: &mut dyn FnMut(),
) {
    while has_job() {
        match child_busy() {
            None => break,
            Some(false) => break,
            Some(true) => sleep(),
        }
    }
}

/// 再生管理者（映画の保持と一時停止）。
#[derive(Debug, Default)]
pub struct MovieManager {
    /// 現在の映画。
    pub current: Option<i32>,
    /// 一時停止中の映画。
    pub paused: Option<i32>,
}

impl MovieManager {
    /// 現在の映画を一時停止する。
    /// 現在が無ければ即座に戻る。既に一時停止中があれば警告シームを
    /// 呼ぶ。優先度ブースト解除シームを呼び、現在の映画を一時停止側へ
    /// 移して現在を空にする。
    pub fn pause_movie(&mut self, warn: &mut dyn FnMut(&str), disable_boost: &mut dyn FnMut(i32)) {
        let cur = match self.current {
            None => return,
            Some(c) => c,
        };
        if self.paused.is_some() {
            warn("DEFAULT: Trying to pause a movie while another movie is already paused.  This is not currently supported.");
        }
        disable_boost(cur);
        self.paused = self.current;
        self.current = None;
    }
    /// 一時停止を再開する。
    /// 現在があれば何もしない。一時停止中があれば現在へ戻し、
    /// 解除シームを呼ぶ。
    pub fn resume_movie(&mut self, unpause_seam: &mut dyn FnMut(i32)) {
        if self.current.is_some() {
            return;
        }
        if let Some(p) = self.paused.take() {
            self.current = Some(p);
            unpause_seam(p);
        }
    }
}

/// 比率計算：第一使用なら第一仮想値 / 除数 A、そうでなければ
/// 第二仮想値 / 除数 B を float で返す。
pub fn compute_ratio(v_first: i32, v_second: i32, div_a: u32, div_b: u32, use_first: bool) -> f32 {
    if use_first {
        v_first as f32 / div_a as f32
    } else {
        v_second as f32 / div_b as f32
    }
}

/// 調整値計算：直接指定なら第三仮想値をそのまま返す。そうでなければ
/// 第三仮想値 +（第一仮想値 − 値 × 倍率）/ 2.0 を double で計算して返す。
pub fn compute_adjusted_value(v_third: i32, v_first: i32, scale: f32, value: u32, direct: bool) -> f32 {
    if direct {
        return v_third as f32;
    }
    (v_third as f64 + ((v_first as f64 - value as f64 * scale as f64) / 2.0)) as f32
}

/// 有効時のみ（第二仮想値 − 値 × 引数）/ 2.0 を返し、無効なら 0.0。
pub fn centered_offset(v_second: i32, value: f32, b: u32, enabled: bool) -> f32 {
    if !enabled {
        return 0.0;
    }
    (v_second as f32 - b as f32 * value) / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Mgr { fail_textures: bool }
    impl PlaybackManager for Mgr {
        fn renderer(&mut self) -> i32 { 42 }
        fn frame_rate(&mut self, _w: u32, _h: u32, _l: bool) -> f32 { 1.5 }
        fn width_scale(&mut self, t: f32, _w: u32, _l: bool) -> f32 { t * 2.0 }
        fn height_scale(&mut self, t: f32, _h: u32, _l: bool) -> f32 { t * 3.0 }
        fn create_textures(&mut self, _r: i32, _w: u32, _h: u32) -> Option<u32> {
            if self.fail_textures { None } else { Some(7) }
        }
        fn warn(&mut self, _n: &str) {}
    }

    #[test]
    fn init_playback_paths() {
        let mut f = PlaybackFile::default();
        let mut mgr = Mgr { fail_textures: false };
        assert!(init_playback(&mut f, "a", false, false, &mut |_| Some(PlaybackSize { width: 4, height: 2 }), &mut mgr));
        assert_eq!(f.width_scale, 3.0);
        assert_eq!(f.height_scale, 4.5);
        let mut f2 = PlaybackFile::default();
        assert!(!init_playback(&mut f2, "a", false, false, &mut |_| None, &mut mgr));
        let mut f3 = PlaybackFile { size: Some(PlaybackSize { width: 1, height: 1 }), ..Default::default() };
        let mut mgr3 = Mgr { fail_textures: true };
        assert!(!init_playback(&mut f3, "a", true, false, &mut |_| None, &mut mgr3));
        assert_eq!(f3.fade_index, 0);
    }

    #[test]
    fn ratio_and_adjusted() {
        assert_eq!(compute_ratio(100, 50, 4, 5, true), 25.0);
        assert_eq!(compute_ratio(100, 50, 4, 5, false), 10.0);
        assert_eq!(compute_adjusted_value(10, 20, 1.0, 4, false), 18.0);
        assert_eq!(compute_adjusted_value(10, 20, 1.0, 4, true), 10.0);
        assert_eq!(centered_offset(20, 2.0, 3, true), 7.0);
        assert_eq!(centered_offset(20, 2.0, 3, false), 0.0);
    }

    #[test]
    fn pause_resume_and_basic() {
        let mut m = MovieManager { current: Some(5), paused: None };
        let mut warned = false;
        m.pause_movie(&mut |_| warned = true, &mut |_| {});
        assert!(!warned);
        assert_eq!(m.paused, Some(5));
        assert_eq!(m.current, None);
        let mut unpaused = 0;
        m.resume_movie(&mut |p| unpaused = p);
        assert_eq!(unpaused, 5);
        assert_eq!(BasicFields::reset().f, 1.0);
    }


    #[test]
    fn decode_and_pump() {
        let mut tiles = vec![10, 20].into_iter();
        let r = decode_frame(&mut || {}, &mut || tiles.next(), &mut |t| t, &mut || {});
        assert!(r);
        let mut msgs = vec![true, true, false].into_iter();
        assert!(pump_messages_until_empty(&mut || msgs.next().unwrap_or(false), &mut || {}, &mut || {}, false));
    }
}
