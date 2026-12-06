//! B138 下書き共通シーム（台帳 S015、魔法／効果／セーブ系の塊）。
//!
//! 台帳トレースに現れる未モデル化の外部呼び出し（仮想スロット、
//! グローバルサービス、他サブシステムへの委譲、オブジェクト生成）は
//! 発明した本体を持たず、このモジュールのイベント記録か、行ごとに
//! 渡されるクロージャとして分離する。検証フェーズではイベント列と
//! フィールド変更をトレースと1行ずつ照合する前提。

/// 副作用イベントの記録先。呼び出し順序そのものがトレースの一部
/// なので、発生順に文字列で残す。
#[derive(Default, Debug, PartialEq)]
pub struct Events(pub Vec<String>);

impl Events {
    pub fn new() -> Self {
        Self(Vec::new())
    }
    pub fn record(&mut self, what: String) {
        self.0.push(what);
    }
    pub fn record0(&mut self, what: &str) {
        self.0.push(what.to_string());
    }
}

/// 3成分ベクトル（トレースの x/y/z フィールド組）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
