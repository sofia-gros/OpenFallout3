//! # 正典ロードボディ共通のファイルシーム
//!
//! レコード読み込みボディ（フォーム側のロード関数）が使う
//! ファイルオブジェクトの振る舞いを、呼出順序ログ付きでモデル化する。
//! 正典の呼出列は「型チェック → Clear/Reset（行により有無）→
//! 共通ロード → フラグ設定（行により位置が異なる）→ チャンクループ」
//! であり、各ロードボディはこのシームに対してその順序を再現する。
//! 実際のファイル先頭との対応付け（呼出側の配線）はロードボディの
//! トレース外として分離する。

use std::collections::VecDeque;

/// スクリプト可能なファイルシーム。
#[derive(Clone, Debug, Default)]
pub struct LoadFile {
    /// 型チェック呼出が返すフォーム種別値。
    pub form_type: u8,
    /// 次チャンク呼出が順に返すタグ列（0 で終端）。
    pub chunks: VecDeque<u32>,
    /// 現在チャンクのサイズ。
    pub chunk_size: u32,
    /// フォームバージョン／ファイルバージョン。
    pub version: u32,
    /// エンディアン変換が必要か。
    pub endian: bool,
    /// 前進呼出の戻り列（枯渇したら真）。
    pub advance_results: VecDeque<bool>,
    /// u32 読取シームの値。
    pub u32_value: u32,
    /// u16 読取シームの値。
    pub u16_value: u16,
    /// バイト列読取シームの中身。
    pub bytes_value: Vec<u8>,
    /// 呼出順序ログ。
    pub log: Vec<String>,
}

impl LoadFile {
    /// 型チェック値とチャンク列からシームを構築する。
    pub fn new(form_type: u8, chunks: Vec<u32>) -> Self {
        LoadFile {
            form_type,
            chunks: chunks.into(),
            ..Default::default()
        }
    }

    /// 型チェック呼出。
    pub fn check_form_type(&mut self) -> u8 {
        self.log.push("type_check".to_string());
        self.form_type
    }

    /// フォームの Clear 呼出。
    pub fn clear(&mut self) {
        self.log.push("clear".to_string());
    }

    /// フォームの Reset 呼出。
    pub fn reset(&mut self) {
        self.log.push("reset".to_string());
    }

    /// 共通ロード呼出（全ロードボディ共通の前処理）。
    pub fn common_load(&mut self) {
        self.log.push("common_load".to_string());
    }

    /// ロードフラグ設定呼出。
    pub fn set_load_flag(&mut self, value: bool) {
        self.log.push(format!("set_load_flag({value})"));
    }

    /// 次チャンク呼出（列が枯渇したら 0）。
    pub fn next_chunk(&mut self) -> u32 {
        self.chunks.pop_front().unwrap_or(0)
    }

    /// 前進呼出。
    pub fn advance(&mut self) -> bool {
        self.advance_results.pop_front().unwrap_or(true)
    }

    /// バイト列読取呼出: シーム中身を要求サイズに合わせて返す。
    pub fn read_bytes(&mut self, size: u32) -> Vec<u8> {
        self.log.push(format!("read_bytes({size})"));
        let mut out = self.bytes_value.clone();
        out.resize(size as usize, 0);
        out
    }

    /// 文字列読取呼出: バイト列を NUL 終端まで文字列として返す。
    pub fn read_text(&mut self, size: u32) -> String {
        let bytes = self.read_bytes(size);
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        String::from_utf8_lossy(&bytes[..end]).into_owned()
    }

    /// u32 読取呼出。
    pub fn read_u32(&mut self) -> u32 {
        self.log.push("read_u32".to_string());
        self.u32_value
    }

    /// u16 読取呼出。
    pub fn read_u16(&mut self) -> u16 {
        self.log.push("read_u16".to_string());
        self.u16_value
    }

    /// 固定ブロック読取呼出（データ本体の括り読み）。
    pub fn read_block(&mut self, size: u32) -> Vec<u8> {
        self.log.push(format!("read_block({size})"));
        let mut out = self.bytes_value.clone();
        out.resize(size as usize, 0);
        out
    }

    /// サブオブジェクト側ハンドラ呼出の記録。
    pub fn call(&mut self, name: &str) {
        self.log.push(name.to_string());
    }
}

/// FourCC 文字列からチャンクタグ値（リトルエンディアン）を作る。
pub const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
