//! グローバルデータ payload のうち、文法が確定したエントリのモデル。
//!
//! 現在モデル化しているのは **タイプ 1 = プレイヤー／ワールド位置状態**
//! のみ。他タイプ (0, 2..=11, 1000) の payload は `SaveFile` が
//! 名前付きのまま不透明に保持する (文法自体は
//! `~/workspace/openfallout3/phase6-notes/p12save-findings.md` §3 に
//! 確定記録があるが、本クレートへの実装は後続フェーズの入力)。
//!
//! # タイプ 1 の根拠
//! 保存 `FUN_006d13c0` / 読込 `FUN_006d1490` (Ghidra デコンパイルと
//! f3_decomp の両方で一致、p12save-findings.md §3)。ファイル側の
//! フレーミングは spacer 文法で、位置は **12 バイト 1 フィールド**
//! として書かれる。実セーブ 10 件すべてで本モデルと同順のフィールド列が
//! 過不足なく完全消費されることが実証済み (同 §9 の仲裁結果)。
//!
//! フィールド順 (保存側の書き込み順そのまま):
//! 1. `u32` — DataHandler (`DAT_0106cdcc`) +0x194 の生値。役割は
//!    未同定のため、そのまま保持する (findings §6 の residue R2 周辺)。
//! 2. formID (u24be) — `FUN_00b35640(0)` の結果。読込側は
//!    TESWorldSpace として解決する (ワールドスペース)。
//! 3. `u32` グリッド X (`DAT_0107a0d8` +0x24)、`u32` グリッド Y (+0x28)。
//! 4. formID (u24be) — プレイヤーの親セル (`FUN_004e8880()`、
//!    無ければ Player +0x3C)。
//! 5. 位置 12 バイト — Player +0x2C..0x38 の 3 × f32。
//! 6. 末尾ブロック (`FUN_00657ca0` 保存 / `FUN_00657d50` 読込):
//!    formID (u24be) — `(player->FUN_007705b0())->+0x10`、
//!    `u32` — そのオブジェクトの +0x04、`f32` — `FUN_00657c10()` の
//!    結果、`u32` — `player->FUN_006f4cd0()` の結果、`u8` —
//!    `DAT_01071b70` のフラグ。末尾 4 フィールドはオフセット水準でのみ
//!    確定しており役割は未同定 (findings §6 の residue R2)。
//!
//! # シーム: 向き (回転) はタイプ 1 に含まれない
//! 読込 `FUN_006d1490` はプレイヤー移動 (`FUN_007820f0`) へ位置と
//! **現在の** 回転 (Player +0x20..0x28) を渡しており、回転をファイル
//! からは復元しない。したがって本モデルに回転フィールドは存在しない。
//! プレイヤー回転の永続化は ACHR 変更レコード payload 側の領分だが、
//! そちらは findings §6 の residue R8 (クラス別 payload 本体は
//! 未モデル化) のため、本モデルでは扱わない。

use crate::error::{Result, SaveError};
use crate::payload::{SpacerReader, SpacerWriter};

/// グローバルデータのタイプ ID: プレイヤー／ワールド位置状態。
pub const GLOBAL_DATA_TYPE_PLAYER_WORLD: u32 = 1;

/// グローバルデータのタイプ ID: グローバル変数表 (`FUN_006d1e80`, `f3blk_006c0000_o2.cpp:6343-6355`)。
pub const GLOBAL_DATA_TYPE_GLOBAL_VARIABLES: u32 = 3;

/// グローバル変数表 (グローバルデータ タイプ 3)。
/// 原典 `FUN_006d1e80`: spacer `u32 count` に続き `(u24be form_id, f32 value)` の列。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlobalVariablesState {
    pub entries: Vec<(u32, f32)>,
}

impl GlobalVariablesState {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = SpacerWriter::default();
        w.u32(self.entries.len() as u32);
        for &(form_id, value) in &self.entries {
            w.u24be(form_id);
            w.f32(value);
        }
        w.into_inner()
    }

    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = SpacerReader::new(data);
        let count = r.u32()? as usize;
        if count > 65_536 {
            return Err(SaveError::InvalidBlock(format!(
                "global variables count out of range: {count}"
            )));
        }
        let mut entries = Vec::with_capacity(count);
        for _ in 0..count {
            let form_id = r.u24be()?;
            let value = r.f32()?;
            entries.push((form_id, value));
        }
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "trailing bytes in global variables block: {}",
                r.remaining()
            )));
        }
        Ok(Self { entries })
    }
}

/// プレイヤー／ワールド位置状態 (グローバルデータ タイプ 1)。
/// formID フィールドはすべてセーブ名前空間の 24 ビット格納値。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayerWorldState {
    /// DataHandler +0x194 の生値 (役割未同定、そのまま保持)。
    pub data_handler_field_194: u32,
    /// ワールドスペースの formID (読込側で TESWorldSpace として解決)。
    pub worldspace: u32,
    /// 現在地のグリッド X (`DAT_0107a0d8` +0x24)。
    pub grid_x: u32,
    /// 現在地のグリッド Y (`DAT_0107a0d8` +0x28)。
    pub grid_y: u32,
    /// プレイヤーの親セルの formID。
    pub parent_cell: u32,
    /// プレイヤー位置 (Player +0x2C..0x38)。
    pub position: [f32; 3],
    /// 末尾ブロック: `(player->FUN_007705b0())->+0x10` の formID
    /// (役割未同定、そのまま保持)。
    pub tail_form_id: u32,
    /// 末尾ブロック: そのオブジェクトの +0x04 (役割未同定)。
    pub tail_object_field_04: u32,
    /// 末尾ブロック: `FUN_00657c10()` の結果 (役割未同定)。
    pub tail_float: f32,
    /// 末尾ブロック: `player->FUN_006f4cd0()` の結果 (役割未同定)。
    pub tail_player_value: u32,
    /// 末尾ブロック: `DAT_01071b70` のフラグ (役割未同定)。
    pub tail_flag: u8,
}

impl PlayerWorldState {
    /// spacer 文法で書き出す (グローバルデータ payload の中身)。
    pub fn encode(&self) -> Vec<u8> {
        let mut w = SpacerWriter::default();
        w.u32(self.data_handler_field_194);
        w.u24be(self.worldspace);
        w.u32(self.grid_x);
        w.u32(self.grid_y);
        w.u24be(self.parent_cell);
        // 位置は 3 × f32 を 1 フィールドとして書く (保存側が
        // FUN_006e1830 で 12 バイトを一括書き込みするため)。
        let mut pos = [0u8; 12];
        for (i, v) in self.position.iter().enumerate() {
            pos[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        w.field(&pos);
        w.u24be(self.tail_form_id);
        w.u32(self.tail_object_field_04);
        w.f32(self.tail_float);
        w.u32(self.tail_player_value);
        w.u8(self.tail_flag);
        w.into_inner()
    }

    /// spacer 文法で読み取る。payload 全体が過不足なく消費されない
    /// 場合はエラー。
    pub fn decode(data: &[u8]) -> Result<Self> {
        let mut r = SpacerReader::new(data);
        let data_handler_field_194 = r.u32()?;
        let worldspace = r.u24be()?;
        let grid_x = r.u32()?;
        let grid_y = r.u32()?;
        let parent_cell = r.u24be()?;
        let pos = r.field(12)?;
        let position = [
            f32::from_le_bytes([pos[0], pos[1], pos[2], pos[3]]),
            f32::from_le_bytes([pos[4], pos[5], pos[6], pos[7]]),
            f32::from_le_bytes([pos[8], pos[9], pos[10], pos[11]]),
        ];
        let tail_form_id = r.u24be()?;
        let tail_object_field_04 = r.u32()?;
        let tail_float = r.f32()?;
        let tail_player_value = r.u32()?;
        let tail_flag = r.u8()?;
        if !r.is_empty() {
            return Err(SaveError::InvalidBlock(format!(
                "{} unconsumed bytes in player world state payload",
                r.remaining()
            )));
        }
        Ok(Self {
            data_handler_field_194,
            worldspace,
            grid_x,
            grid_y,
            parent_cell,
            position,
            tail_form_id,
            tail_object_field_04,
            tail_float,
            tail_player_value,
            tail_flag,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> PlayerWorldState {
        PlayerWorldState {
            data_handler_field_194: 0x1122_3344,
            worldspace: 0x0000_003C,
            grid_x: 5,
            grid_y: 0xFFFF_FFFE,
            parent_cell: 0x0001_9ABC,
            position: [1234.5, -678.25, 90.0],
            tail_form_id: 0x0002_ABCD,
            tail_object_field_04: 0x0BAD_F00D,
            tail_float: 0.25,
            tail_player_value: 77,
            tail_flag: 1,
        }
    }

    #[test]
    fn player_world_roundtrip() {
        let state = sample();
        let bytes = state.encode();
        assert_eq!(PlayerWorldState::decode(&bytes).unwrap(), state);
    }

    #[test]
    fn player_world_byte_layout() {
        // spacer 文法の実バイト列: 各フィールドの直後に 0x7C。
        // 位置は 12 バイト 1 フィールド (spacer は末尾に 1 個だけ)。
        let bytes = sample().encode();
        let mut expected: Vec<u8> = Vec::new();
        expected.extend_from_slice(&0x1122_3344u32.to_le_bytes());
        expected.push(0x7C);
        expected.extend_from_slice(&[0x00, 0x00, 0x3C]); // worldspace u24be
        expected.push(0x7C);
        expected.extend_from_slice(&5u32.to_le_bytes());
        expected.push(0x7C);
        expected.extend_from_slice(&0xFFFF_FFFEu32.to_le_bytes());
        expected.push(0x7C);
        expected.extend_from_slice(&[0x01, 0x9A, 0xBC]); // parent cell u24be
        expected.push(0x7C);
        for v in [1234.5f32, -678.25, 90.0] {
            expected.extend_from_slice(&v.to_le_bytes());
        }
        expected.push(0x7C);
        expected.extend_from_slice(&[0x02, 0xAB, 0xCD]); // tail formID u24be
        expected.push(0x7C);
        expected.extend_from_slice(&0x0BAD_F00Du32.to_le_bytes());
        expected.push(0x7C);
        expected.extend_from_slice(&0.25f32.to_le_bytes());
        expected.push(0x7C);
        expected.extend_from_slice(&77u32.to_le_bytes());
        expected.push(0x7C);
        expected.push(1);
        expected.push(0x7C);
        assert_eq!(bytes, expected);
    }

    #[test]
    fn player_world_decode_rejects_garbage() {
        let bytes = sample().encode();
        // 末尾の余りはエラー
        let mut long = bytes.clone();
        long.extend_from_slice(&[0x00, 0x7C]);
        assert!(PlayerWorldState::decode(&long).is_err());
        // 切り詰めはエラー
        assert!(PlayerWorldState::decode(&bytes[..bytes.len() - 1]).is_err());
        assert!(PlayerWorldState::decode(&[]).is_err());
        // spacer 破壊はエラー
        let mut bad = bytes.clone();
        bad[4] = 0;
        assert!(PlayerWorldState::decode(&bad).is_err());
    }
}
