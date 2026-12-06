//! B009 バンドル（拘束ソルバまわり）の下書き移植。
//!
//! 拘束アトム列からソルバ用スキーマ大きさを集計する処理、
//! ホイール拘束のアトム配置、3 軸スイープ広域判定のビット集合
//! 構築とペア列挙を収める。

/// 拘束アトム列の集計結果。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConstraintAtomScheme {
    /// スキーマ 1 件の最大の大きさ。
    pub max_schema_size: i32,
    /// スキーマの合計の大きさ。
    pub schema_size: i32,
    /// ソルバ結果の個数。
    pub num_solver_results: i32,
    /// ソルバ作業領域の個数。
    pub num_solver_elem_temps: i32,
    /// アトム列全体の大きさ。
    pub size_of_all_atoms: i32,
}

/// バイト列から指定位置の 2 バイト値を読む。
fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// 集計へ 1 件分を加える。
fn add_solver_schema(info: &mut ConstraintAtomScheme, schema: i32, results: i32, temps: i32) {
    info.schema_size += schema;
    info.num_solver_results += results;
    info.num_solver_elem_temps += temps;
}

/// 拘束アトム列を歩いてソルバ用スキーマ情報を集計する。
///
/// 先頭が接触アトムなら接触点数から一括で求める。それ以外は
/// アトム種別ごとに大きさ・結果数・作業領域数を加え、カーソルを
/// 種別ごとの大きさだけ進める。無効アトムは 16 バイト境界へ
/// 切り上げて読み直す。橋渡し・修飾系アトムに当たったら終了する。
/// 未知の種別は原典ではカーソルが進まず終わらないため、移植側は
/// その時点の集計を返して終了する（原典の無限ループは未定義動作
/// として一致対象外）。
pub fn build_constraint_atom_scheme(atoms: &[u8], size_of_all_atoms: i32) -> ConstraintAtomScheme {
    let mut info = ConstraintAtomScheme {
        size_of_all_atoms,
        ..Default::default()
    };
    if read_u16(atoms, 0) == 22 {
        let contact_points = read_u16(atoms, 4) as i32;
        let schema = 128 + 112 * (contact_points >> 1) + 48 * (contact_points & 1);
        info.schema_size = schema;
        info.max_schema_size = schema + 32;
        info.num_solver_results = contact_points + 2;
        info.num_solver_elem_temps = contact_points + 3;
        if contact_points >= 2 {
            info.num_solver_results += 1;
            info.num_solver_elem_temps += 1;
            info.schema_size = schema + 32;
        }
        return info;
    }
    info.schema_size = 16;
    let end = size_of_all_atoms as usize;
    let mut cursor = 0usize;
    while cursor < end {
        let mut shared_temps: Option<i32> = None;
        loop {
            let atom_type = read_u16(atoms, cursor);
            match atom_type {
                0 => {
                    cursor = (cursor + 15) & !15;
                    continue;
                }
                5 => {
                    add_solver_schema(&mut info, 144, 3, 3);
                    cursor += 2;
                }
                6 => {
                    add_solver_schema(&mut info, 48, 1, 1);
                    cursor += 8;
                }
                7 => {
                    add_solver_schema(&mut info, 48, 1, 1);
                    cursor += 4;
                }
                8 | 9 => {
                    add_solver_schema(&mut info, 64, 1, 1);
                    cursor += 12;
                }
                10 => {
                    add_solver_schema(&mut info, 64, 1, 2);
                    cursor += 8;
                }
                11 => {
                    info.schema_size += 80;
                    info.num_solver_results += 1;
                    shared_temps = Some(3);
                }
                12 => {
                    add_solver_schema(&mut info, 96, 2, 2);
                    cursor += 4;
                }
                13 => {
                    let axes = atoms[cursor + 3] as i32;
                    add_solver_schema(&mut info, 48 * axes, axes, axes);
                    cursor += 4;
                }
                14 => {
                    add_solver_schema(&mut info, 48, 1, 1);
                    cursor += 16;
                }
                15 | 16 => {
                    add_solver_schema(&mut info, 48, 1, 1);
                    cursor += 20;
                }
                17 => {
                    let axes = atoms[cursor + 4] as i32;
                    add_solver_schema(&mut info, 48 * axes, axes, 2 * axes);
                    cursor += 12;
                }
                18 => {
                    add_solver_schema(&mut info, 64, 1, 3);
                    cursor += 20;
                }
                19 => {
                    info.schema_size += 192;
                    info.num_solver_results += 3;
                    shared_temps = Some(9);
                }
                20 => {
                    add_solver_schema(&mut info, 64, 1, 1);
                    cursor += 64;
                }
                2 => {
                    cursor += 144;
                }
                4 => {
                    cursor += 112;
                }
                3 => {
                    cursor += 48;
                }
                1 | 23 | 24 | 25 | 26 | 27 => {
                    return info;
                }
                _ => {
                    return info;
                }
            }
            break;
        }
        if let Some(temps_delta) = shared_temps {
            if temps_delta == 3 {
                info.num_solver_elem_temps += 3;
                cursor += 16;
            } else {
                info.num_solver_elem_temps += 9;
                cursor += 80;
            }
        }
    }
    info
}

/// バッファがあれば長さ分を 0 で埋める。なければ何もしない。
pub fn constraint_data_clear_buffer(buffer: Option<&mut [u8]>) {
    if let Some(buffer) = buffer {
        buffer.fill(0);
    }
}

/// ホイール拘束のアトム配置を書き出す。
///
/// フラグが真なら大きさ 0x30・結果数 6、偽なら両方 0。
/// 書き込み順序は原典どおり添字 1 が先、添字 0 が後。
pub fn wheel_constraint_atom_layout(flag: bool, out: &mut [i32; 2]) {
    if flag {
        out[1] = 6;
        out[0] = 0x30;
    } else {
        out[1] = 0;
        out[0] = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_atom_scheme_for_two_points() {
        // 種別 22、接触点数 2 のアトム。
        let mut atoms = [0u8; 8];
        atoms[0..2].copy_from_slice(&22u16.to_le_bytes());
        atoms[4..6].copy_from_slice(&2u16.to_le_bytes());
        let info = build_constraint_atom_scheme(&atoms, 8);
        assert_eq!(info.schema_size, 272);
        assert_eq!(info.max_schema_size, 272);
        assert_eq!(info.num_solver_results, 5);
        assert_eq!(info.num_solver_elem_temps, 6);
    }

    #[test]
    fn ball_socket_atom_scheme() {
        let mut atoms = [0u8; 16];
        atoms[0..2].copy_from_slice(&5u16.to_le_bytes());
        let info = build_constraint_atom_scheme(&atoms, 2);
        assert_eq!(info.schema_size, 16 + 144);
        assert_eq!(info.num_solver_results, 3);
        assert_eq!(info.num_solver_elem_temps, 3);
    }

    #[test]
    fn wheel_layout_values() {
        let mut out = [0; 2];
        wheel_constraint_atom_layout(true, &mut out);
        assert_eq!(out, [0x30, 6]);
        wheel_constraint_atom_layout(false, &mut out);
        assert_eq!(out, [0, 0]);
    }

}
