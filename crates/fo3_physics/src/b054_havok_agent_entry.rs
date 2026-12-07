//! B054: エージェントエントリのバイトレイアウト操作 (台帳 G031 00a2b910 / 00a2c5b0)。
//! エントリ先頭 4 バイト (コマンド/種別/接触点数/サイズ)、続くキーペア (各 4 バイト)、
//! TIM エントリの時刻 (オフセット 12) と分離法線 (オフセット 16 の Vec4) の読み書き。

use glam::Vec4;

use crate::b054_havok_agent::{AgentStreamCommand, PADDED_ENTRY_SIZE, TIM_ENTRY_SIZE};

/// エントリ先頭バイト (オフセット 0)。
pub fn entry_stream_command(entry: &[u8]) -> u8 {
    entry[0]
}

/// エージェント種別バイト (オフセット 1)。
pub fn entry_agent_type(entry: &[u8]) -> u8 {
    entry[1]
}

/// 接触点数バイト (オフセット 2)。
pub fn entry_num_contact_points(entry: &[u8]) -> u8 {
    entry[2]
}

/// エントリ全体のバイト数 (オフセット 3)。
pub fn entry_size(entry: &[u8]) -> u8 {
    entry[3]
}

/// エントリのサイズバイトを書き換える。
pub fn set_entry_size(entry: &mut [u8], size: usize) {
    entry[3] = size as u8;
}

/// 形状キー A (オフセット 4、リトルエンディアン)。
pub fn entry_shape_key_a(entry: &[u8]) -> u32 {
    u32::from_le_bytes(entry[4..8].try_into().unwrap())
}

/// 形状キー B (オフセット 8、リトルエンディアン)。
pub fn entry_shape_key_b(entry: &[u8]) -> u32 {
    u32::from_le_bytes(entry[8..12].try_into().unwrap())
}

/// キーペアをエントリへ書く (オフセット 4 と 8)。
pub fn write_entry_shape_keys(entry: &mut [u8], key_a: u32, key_b: u32) {
    entry[4..8].copy_from_slice(&key_a.to_le_bytes());
    entry[8..12].copy_from_slice(&key_b.to_le_bytes());
}

/// TIM エントリの分離法線時刻 (オフセット 12)。
pub fn entry_time_of_separating_normal(entry: &[u8]) -> f32 {
    f32::from_le_bytes(entry[12..16].try_into().unwrap())
}

/// TIM エントリの分離法線時刻を書く。
pub fn set_entry_time_of_separating_normal(entry: &mut [u8], time: f32) {
    entry[12..16].copy_from_slice(&time.to_le_bytes());
}

/// TIM エントリの分離法線 (オフセット 16 の Vec4)。
pub fn entry_separating_normal(entry: &[u8]) -> Vec4 {
    let f = |o: usize| f32::from_le_bytes(entry[o..o + 4].try_into().unwrap());
    Vec4::new(f(16), f(20), f(24), f(28))
}

/// TIM エントリの分離法線を書く。
pub fn set_entry_separating_normal(entry: &mut [u8], normal: Vec4) {
    for (i, v) in [normal.x, normal.y, normal.z, normal.w].iter().enumerate() {
        entry[16 + i * 4..20 + i * 4].copy_from_slice(&v.to_le_bytes());
    }
}

/// 破棄時のエージェントデータ開始オフセット: コマンドの下位ビット列が
/// CALL_WITH_TIM (4) と一致する場合は TIM エントリの直後、それ以外は
/// パディング付きエントリの直後 (正典の (command & 0xe) == 4 判定)。
pub fn destroy_agent_data_offset(stream_command: u8) -> usize {
    if (stream_command & 0xe) == AgentStreamCommand::CallWithTim.to_byte() {
        TIM_ENTRY_SIZE
    } else {
        PADDED_ENTRY_SIZE
    }
}
