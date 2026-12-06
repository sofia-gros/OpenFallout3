//! # fo3_combat — 戦闘解決と V.A.T.S. (Phase 7)
//!
//! 原典 Fallout3.exe v1.7.0.3 の戦闘解決を、バイナリ解析 (Ghidra) と
//! 実データ (Fallout3.esm) から再構成したクレート。リポジトリには
//! 本クレート以前、戦闘コードは存在しなかった。
//!
//! 根拠となる原典関数:
//! - `FUN_00583a40` — 紙面ダメージ (Pip-Boy 表示と実ヒットの基礎計算)
//! - `FUN_00583cb0` — 期待ダメージ評価 (AI/表示用の期待値。雑誌 DPS 尾部は seam)
//! - `FUN_005838a0` — 弾薬ボーナス項
//! - `FUN_00582b90` — 腕の使用可否 (アームコンディション)
//! - `FUN_00582c90` — 銃器拡散の係数群
//! - `FUN_005830a0` — V.A.T.S. 命中率 (内部にデバッグ文字列で中間量の名前が残る)
//! - `FUN_0073b220` — 武器の支配スキル AV (武器オブジェクト +0x15c)
//!
//! GMST の解決規則: 原典は `.data` の設定テーブル
//! (12 バイト要素 {f32 値, 名前ポインタ, 説明}) を持ち、
//! **値スロットは名前ポインタの 4 バイト前** にある。実行時の値は
//! Fallout3.esm の GMST があればそれ、無ければ exe 静的デフォルト。
//! 本クレートの [`CombatSettings`] はこの規則を再現する。
//!
//! ## Seam 台帳 (未接続・モデル化箇所。捏造ではなく明示する)
//! - S1 `S-ammo-field`: 弾薬ボーナス項が読む float (原典オブジェクト +0x78) の
//!   レコード側同定が未確定。提供側は AMMO DATA の Speed を既定とする。
//! - S2 `S-skill-av`: 武器→支配スキル AV の導出表。原典はメモリ上の武器
//!   オブジェクトに保持するが、レコードからの導出規則は未確定のため
//!   アニメーション種別+弾薬からの表で代用する。
//! - S3 `S-gun-arm-factor`: 紙面ダメージの銃器経路で腕係数が掛かる位置が
//!   逆コンパイル上判読不能。銃器では 1.0 (中立) とする。
//! - S4 `S-perk-hook`: `FUN_00543420` のパーク/効果修正は未モデル化。
//! - S5 `S-dps-tail`: `FUN_00583cb0` の難易度別発射レート/リロード割算尾部は
//!   DPS 表示用として分離し、1 発解決には含めない。
//! - S6 `S-crit-comp`: クリティカルの合成は期待値項 (確率×CRDT ダメージ) から
//!   構成したモデル。
//! - S7 `S-limb-pool`: 部位の体力割合を部位プールとする意味論は BPTD の
//!   フィールド説明に基づくモデル。
//! - S8 `S-wear`: 防具/武器の摩耗率は GMST 値のみ確定、単位は未確定。
//! - S9 `S-spread-assembly`: 拡散の係数は全て原典確定だが、最終合成は
//!   レジスタ渡しで判読不能なためモデル化した。
//! - S10 `S-vats-input`: V.A.T.S. 銃器経路の距離スケーリング (`FUN_00c046e0`)
//!   と拡散半径の供給は呼び出し側責務として入力化した。
//! - S11 `S-expl-falloff`: 爆発の減衰形状は未抽出のため線形モデル。
//! - S12 `S-csty-semantics`: CSTY バイト列の行動名対応はレイアウト水準。

pub mod a1;
pub mod a10;
pub mod a2;
pub mod a3;
pub mod a4;
pub mod a5;
pub mod a6;
pub mod a7;
pub mod a8;
pub mod a9;
pub mod ai_process;
pub mod damage;
pub mod explosion;
pub mod hit;
pub mod projectile;
pub mod rng;
pub mod settings;
pub mod state;
pub mod style;
pub mod vats;

/// a1〜a10 (B1-19a 下書き) が `crate::` で参照する共有シーム型。
/// 原典ポインタの不透明 ID (0 = null)。
pub type Id = u32;

/// 3 成分ベクトル (原典のベクトル値の受け渡し用シーム型)。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl V3 {
    pub fn sub(self, o: V3) -> V3 {
        V3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    pub fn add(self, o: V3) -> V3 {
        V3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
    pub fn scale(self, s: f32) -> V3 {
        V3 { x: self.x * s, y: self.y * s, z: self.z * s }
    }
    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn sq_len(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }
}

/// 4 成分ベクトル (原典のベクトル値の受け渡し用シーム型)。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl V4 {
    pub fn sub(self, o: V4) -> V4 {
        V4 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z, w: self.w - o.w }
    }
    pub fn add(self, o: V4) -> V4 {
        V4 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z, w: self.w + o.w }
    }
}

pub use damage::{
    apply_damage_resistance, arm_usability, condition_factor, condition_jam_factor,
    condition_rate_of_fire_factor, expected_damage, paper_damage, resolve_hit, round_to_step,
    skill_factor, ExpectedDamageInput, ExpectedDamageWeapon, HitResolution, HitTargetState,
    WeaponDamagePerkHook,
};
pub use hit::{gun_spread_deg, vats_hit_chance, Posture, VatsChanceInput, VatsTarget, VatsWeapon};
pub use rng::{CombatRng, GlobalRng, ScriptedRng};
pub use settings::CombatSettings;
pub use state::{av, ActorValues, AvSet, BodyPartTarget, WeaponAttack};
pub use vats::{attack_ap_cost, max_action_points};
