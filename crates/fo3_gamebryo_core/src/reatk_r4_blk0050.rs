//! 原典ファイル f3blk_00500000_o2.cpp の2行 (音楽フォーム構築 / 初期化コマンド構築)。
//! 大域値: vtable 表はアドレス同定済みの表識別子として保持する (エントリ数は下限値のみ
//! 実測のため、実エントリ列は named seam `SeamVtableEntries` とし推測で埋めない)。

use std::cell::Cell;

/// 音響ファイル側の表識別子。 // origin 0x00dd18e4
pub const SOUND_FILE_TABLE: u32 = 0x00dd_18e4;
/// 音楽の音響側表識別子。 // origin 0x00dd18fc
pub const MUSIC_SOUND_TABLE: u32 = 0x00dd_18fc;
/// 音楽本体の表識別子。 // origin 0x00dd1914
pub const MUSIC_TABLE: u32 = 0x00dd_1914;
/// 初期化コマンドの表識別子。 // origin 0x00dd3d0c
pub const INIT_COMMAND_TABLE: u32 = 0x00dd_3d0c;

thread_local! {
    /// スレッドローカル bool (初期値 false)。 // origin 0x0117c250
    pub static COMMAND_TLS_FLAG: Cell<bool> = const { Cell::new(false) };
}

/// 音楽フォーム (基底フォーム + 音響ファイル部)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MusicForm {
    /// 本体表識別子。
    pub table: u32,
    /// 種別バイト。
    pub type_byte: u8,
    /// 音響側表識別子。
    pub sound_table: u32,
    /// ファイル文字列 (ポインタ/長さ/容量のうち長さと容量のみモデル化)。
    pub file_len: u16,
    /// ファイル文字列の容量。
    pub file_cap: u16,
    /// 追加フィールド1 (揮発性ゼロ初期化対象)。
    pub extra_a: i32,
    /// 追加フィールド2 (揮発性ゼロ初期化対象)。
    pub extra_b: i32,
}

/// 音楽フォームを構築する。基底構築 seam は原典の基底コンストラクタ呼び出しに対応。
pub fn construct_music(base_ctor: impl FnOnce()) -> MusicForm {
    base_ctor();
    // 音響ファイル部の構築で先に SOUND_FILE_TABLE が入るが、本体構築で上書きされる。
    let mut form = MusicForm { sound_table: SOUND_FILE_TABLE, ..Default::default() };
    form.table = MUSIC_TABLE;
    form.sound_table = MUSIC_SOUND_TABLE;
    form.extra_a = 0;
    form.extra_b = 0;
    form.type_byte = 0x66;
    form
}

/// 初期化コマンドオブジェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InitCommand {
    /// 表識別子。
    pub table: u32,
    /// 種別バイト。
    pub type_byte: u8,
    /// フィールド群 (原典のオフセット順)。
    pub fields: [u32; 13],
    /// 浮動小数フィールド3件。
    pub floats: [f32; 3],
    /// 浮動小数の直後のフィールド。
    pub after_floats: u32,
    /// 揮発性フィールド。
    pub volatile_field: u32,
    /// 末尾フィールド3件。
    pub tail: [u32; 3],
}

/// 初期化コマンドを構築する (原典の代入順序どおり)。
pub fn construct_init_command(base_ctor: impl FnOnce()) -> InitCommand {
    base_ctor();
    let mut cmd = InitCommand::default();
    cmd.table = INIT_COMMAND_TABLE;
    cmd.volatile_field = 0;
    cmd.tail = [0, 0, 0];
    cmd.fields = [0; 13];
    COMMAND_TLS_FLAG.with(|f| f.set(false));
    cmd.floats = [0.0, 0.0, 0.0];
    cmd.after_floats = 0;
    cmd.type_byte = 0x11;
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_trace() {
        let m = construct_music(|| {});
        assert_eq!(m.table, MUSIC_TABLE);
        assert_eq!(m.sound_table, MUSIC_SOUND_TABLE);
        assert_eq!((m.extra_a, m.extra_b, m.type_byte), (0, 0, 0x66));
    }
    #[test]
    fn init_command_trace() {
        COMMAND_TLS_FLAG.with(|f| f.set(true));
        let c = construct_init_command(|| {});
        assert_eq!(c.table, INIT_COMMAND_TABLE);
        assert_eq!(c.type_byte, 0x11);
        assert_eq!(c.floats, [0.0; 3]);
        assert!(!COMMAND_TLS_FLAG.with(|f| f.get()));
    }
}
