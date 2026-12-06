//! スケルトン補助の下書き: キー検索、フラグ消去、範囲検証、
//! トラック→骨マッピング、全域変換ラッパ、親チェーン走査、
//! 修飾子制約アトム書き込み、スロット一括変換ディスパッチ。

/// キーで線形検索: 比較関数が None の場合は大文字小文字を区別しない
/// 文字列比較（シーム側の既定）を使う想定で、ここでは渡された比較で判定する。
/// 一致した位置（short）を返し、無ければ -1。
pub fn find_index_by_key<T>(
    entries: &[&T],
    key: &T,
    compare: impl Fn(&T, &T) -> i32,
) -> i16 {
    for (i, e) in entries.iter().enumerate() {
        if compare(key, e) == 0 {
            return i as i16;
        }
    }
    -1
}

/// エントリ配列のフラグバイト消去: 件数分、各エントリの +4 バイトを 0 にする。
/// 戻り値は消去した件数。
pub fn clear_entry_flag_bytes(flags: &mut [&mut u8], count: usize) -> usize {
    let mut done = 0;
    for i in 0..count.min(flags.len()) {
        *flags[i] = 0;
        done += 1;
    }
    done
}

/// 系列値の範囲検証: 値が負または上限以上なら範囲外として即座に偽を書き、
/// 全て収まれば真を書く。戻り値は書いた値。
pub fn sequence_values_in_range(values: &[i16], limit: i16, out: &mut bool) -> bool {
    for &v in values {
        if v < 0 || v >= limit {
            *out = false;
            return false;
        }
    }
    *out = true;
    true
}

/// トラック→骨マッピングの検証エラー種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackMapError {
    /// 結合が初期化されていない（コード 0x654e3435）
    NotInitialized,
    /// トラック名が無い、または骨名が無い（コード 0x654e3437）
    NoTrackNames,
    /// 対応する骨が無い（コード 0x654e3438）
    NoMatch,
}

/// トラック→骨マッピングの中核: 検証を順に行い（出力先なし/件数不一致→
/// NotInitialized、トラック名件数不一致→NoTrackNames、骨名キー 0→
/// NoTrackNames）、各トラックについて名前表を線形に探し、最後に一致した
/// 骨位置を書く（中断しない）。見つからなければ NoMatch。
/// 成功時は Ok(0)、失敗時は Err（原典の戻り値 1 に対応）。
pub fn map_tracks_to_bones(
    out: &mut [i16],
    out_present: bool,
    track_keys: &[u32],
    track_name_count: usize,
    bone_keys: &[u32],
    compare: impl Fn(u32, u32) -> i32,
) -> Result<i32, TrackMapError> {
    if !out_present || out.len() != track_keys.len() {
        return Err(TrackMapError::NotInitialized);
    }
    if track_name_count != track_keys.len() {
        return Err(TrackMapError::NoTrackNames);
    }
    for &k in bone_keys {
        if k == 0 {
            return Err(TrackMapError::NoTrackNames);
        }
    }
    for (t, &key) in track_keys.iter().enumerate() {
        let mut found = false;
        for (j, &bk) in bone_keys.iter().enumerate() {
            if compare(bk, key) == 0 {
                found = true;
                out[t] = j as i16;
            }
        }
        if !found {
            return Err(TrackMapError::NoMatch);
        }
    }
    Ok(0)
}

/// エラーコード対応表。
pub fn track_map_error_code(e: TrackMapError) -> u32 {
    match e {
        TrackMapError::NotInitialized => 0x654e3435,
        TrackMapError::NoTrackNames => 0x654e3437,
        TrackMapError::NoMatch => 0x654e3438,
    }
}

/// 全域ルート変換を差し込む変換ラッパの引数順序:
/// (第1引数, 第2引数, 全域ルート（アドレス渡し）, 第3引数, 第4引数)。
pub fn call_with_global_arg_order() -> [&'static str; 5] {
    ["arg1", "arg2", "global_root", "arg3", "arg4"]
}

/// 4成分変換の最小表現（位置・回転・拡縮の合成はシーム側）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QsTransform {
    /// 並進
    pub translation: [f32; 3],
    /// 回転（クォータニオン x,y,z,w）
    pub rotation: [f32; 4],
    /// 拡縮
    pub scale: [f32; 3],
}

impl QsTransform {
    /// 単位変換。
    pub fn identity() -> Self {
        Self { translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] }
    }
}

/// ワールド→ローカル変換の中核: 各要素について親インデックスが -1 でなければ
/// 親のワールドを、-1 ならルートを使い、親ワールドの逆 × 自分のワールド
/// （シーム: mul_inverse）をローカルへ書く。
pub fn world_to_local(
    parents: &[i16],
    root: &QsTransform,
    world: &[QsTransform],
    mul_inverse: impl Fn(&QsTransform, &QsTransform) -> QsTransform,
) -> Vec<QsTransform> {
    let mut out = Vec::with_capacity(world.len());
    for (i, w) in world.iter().enumerate() {
        let p = parents[i];
        let parent_world = if p != -1 { &world[p as usize] } else { root };
        out.push(mul_inverse(parent_world, w));
    }
    out
}

/// 親チェーン走査の中核: 開始値が正の場合、上限値と一致するまで
/// 「コールバック（シーム）→親表で次へ」を繰り返す（現在値も毎回更新）。
/// 最後に上限値でもコールバックを呼び、結果バイトは最終値が 0 以上か。
pub fn walk_chain_until_limit(
    parent_table: &[i16],
    start: i16,
    limit: i16,
    mut step_callback: impl FnMut(i32),
) -> bool {
    let mut s: i32 = start as u16 as i32;
    if start > 0 {
        loop {
            if s as i16 == limit {
                break;
            }
            step_callback(s);
            s = parent_table[s as i16 as usize] as i32;
            if s as i16 <= 0 {
                break;
            }
        }
    }
    step_callback(limit as i32);
    (s as i16) >= 0
}

/// 修飾子制約アトムの種別値。
pub const MODIFIER_ATOM_TYPE: u32 = 0x1a;
/// 修飾子制約アトムのサイズ。
pub const MODIFIER_ATOM_SIZE: u32 = 0x30;

/// 修飾子制約の設定結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConstraintWrite {
    /// 既存アトムへ書いた
    UpdatedExisting,
    /// 新規アトム（種別・サイズ付き）を作って書いた
    CreatedNew,
    /// 対象実体が無く何もしなかった
    NoEntity,
}

/// 修飾子制約の中核: 実体が無ければ何もしない。所有者が一致すれば
/// ベクトルの4成分を符号反転する。既存アトム（シームで探索）があれば
/// そこへ、無ければ新規アトムへ書く。
pub fn set_modifier_constraint(
    has_entity: bool,
    entity_owner: i32,
    owner: i32,
    vector: [f32; 4],
    existing_atom: Option<usize>,
) -> (Option<[f32; 4]>, ConstraintWrite) {
    if !has_entity {
        return (None, ConstraintWrite::NoEntity);
    }
    let mut t = vector;
    if entity_owner == owner {
        t = [-t[0], -t[1], -t[2], -t[3]];
    }
    match existing_atom {
        Some(_) => (Some(t), ConstraintWrite::UpdatedExisting),
        None => (Some(t), ConstraintWrite::CreatedNew),
    }
}

/// スロット一括変換ディスパッチ: 件数分、インデックス×0x30 のオフセットで
/// 3つの基底それぞれのスロットへ、幅値を伴って変換（シーム）を呼ぶ。
/// 戻り値は呼び出し回数。
pub fn dispatch_slot_transforms(indices: &[i16], mut call: impl FnMut(i32)) -> usize {
    let mut n = 0;
    for &idx in indices {
        call(idx as i32 * 0x30);
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_index() {
        let a = 1;
        let b = 2;
        let entries = [&a, &b];
        assert_eq!(find_index_by_key(&entries, &2, |x, y| (*x - *y) as i32), 1);
        assert_eq!(find_index_by_key(&entries, &9, |x, y| (*x - *y) as i32), -1);
    }

    #[test]
    fn range_check() {
        let mut out = false;
        assert!(sequence_values_in_range(&[0, 3, 2], 4, &mut out) && out);
        assert!(!sequence_values_in_range(&[0, 4], 4, &mut out) && !out);
        assert!(!sequence_values_in_range(&[-1], 4, &mut out) && !out);
    }

    #[test]
    fn track_mapping() {
        let mut out = [0i16; 2];
        // 最後に一致した骨が勝つ
        assert_eq!(
            map_tracks_to_bones(&mut out, true, &[10, 20], 2, &[20, 10, 20], |a, b| (a != b) as i32),
            Ok(0)
        );
        assert_eq!(out, [1, 2]);
        let mut out2 = [0i16; 1];
        assert_eq!(
            map_tracks_to_bones(&mut out2, true, &[99], 1, &[1], |a, b| (a != b) as i32),
            Err(TrackMapError::NoMatch)
        );
        assert_eq!(track_map_error_code(TrackMapError::NoMatch), 0x654e3438);
        let mut out3 = [0i16; 1];
        assert_eq!(
            map_tracks_to_bones(&mut out3, false, &[1], 1, &[1], |a, b| (a != b) as i32),
            Err(TrackMapError::NotInitialized)
        );
    }

    #[test]
    fn chain_walk() {
        // 親表: 3→2→1→0、上限1で停止
        let table = [0i16, 0, 1, 2];
        let mut calls = Vec::new();
        let ok = walk_chain_until_limit(&table, 3, 1, |v| calls.push(v));
        assert!(ok);
        assert_eq!(calls, [3, 2, 1]);
    }

    #[test]
    fn constraint_write_rules() {
        assert_eq!(set_modifier_constraint(false, 1, 1, [1.0, 2.0, 3.0, 4.0], None), (None, ConstraintWrite::NoEntity));
        let (v, w) = set_modifier_constraint(true, 5, 5, [1.0, -2.0, 3.0, -4.0], Some(0));
        assert_eq!(v, Some([-1.0, 2.0, -3.0, 4.0]));
        assert_eq!(w, ConstraintWrite::UpdatedExisting);
        let (_, w2) = set_modifier_constraint(true, 5, 6, [0.0; 4], None);
        assert_eq!(w2, ConstraintWrite::CreatedNew);
        assert_eq!((MODIFIER_ATOM_TYPE, MODIFIER_ATOM_SIZE), (0x1a, 0x30));
    }

    #[test]
    fn slot_dispatch_offsets() {
        let mut offs = Vec::new();
        let n = dispatch_slot_transforms(&[0, 2, 1], |o| offs.push(o));
        assert_eq!(n, 3);
        assert_eq!(offs, [0, 96, 48]);
    }
}
