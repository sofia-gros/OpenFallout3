//! B112 下書き共通シーム。
//!
//! 台帳トレースに現れる未モデル化の外部呼び出し（仮想スロット呼び出し、
//! グローバルサービス、他サブシステムへの委譲）は、発明した本体を持たず、
//! このモジュールのイベント記録シームか、行ごとに渡されるクロージャとして
//! 分離する。検証フェーズではイベント列とフィールド変更をトレースと
//! 1行ずつ照合する前提。

/// 副作用イベントの記録先。呼び出し順序そのものがトレースの一部なので、
/// 発生順に文字列で残す。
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

/// グローバルのメモリ解放サービス（トレースでは IdleHeap 経由の解放呼び出し）。
/// 実体は未モデル化なのでイベントとしてだけ記録する。
pub fn global_free(events: &mut Events, what: &str) {
    events.record(format!("global_free:{what}"));
}

/// 相互ロック付きカウンタ（トレースの InterlockedIncrement/Decrement）。
#[derive(Default, Debug)]
pub struct InterlockedCounter(pub i32);

impl InterlockedCounter {
    pub fn increment(&mut self) -> i32 {
        self.0 += 1;
        self.0
    }
    pub fn decrement(&mut self) -> i32 {
        self.0 -= 1;
        self.0
    }
}
