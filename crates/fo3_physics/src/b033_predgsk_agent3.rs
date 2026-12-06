//! B033 ドラフト: エージェント 3 系のレコード処理 (ハンドラ登録、
//! エントリ削除/挿入/検索、レコードサイズ計算、入力振り分け、
//! 連続物理の分岐)。
//!
//! レコードサイズ計算と分岐条件が中核。実処理先は名前付き
//! シーム (引数) として明示する。

/// スクリプトハンドラ表。8 スロットへ固定の対応でハンドラ
/// トークンを割り当てる (トークンは割当順の抽象 ID)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptHandlerTable {
    /// スロット列 (p0..p7)
    pub slots: [u32; 8],
    /// フィールド 18 (0)
    pub field_18: u32,
    /// フィールド 1c (0)
    pub field_1c: u32,
    /// フィールド 20 (0)
    pub field_20: u32,
    /// フィールド 24 (0)
    pub field_24: u32,
    /// フィールド 30 (1)
    pub field_30: u8,
    /// フィールド 31 (1)
    pub field_31: u8,
    /// フィールド 32 (登録ごとに 0 → 1)
    pub field_32: u8,
}

/// ハンドラトークン: 割当順の抽象 ID。
pub mod handler_token {
    /// スロット p0 のハンドラ
    pub const P0: u32 = 0;
    /// スロット p1 のハンドラ
    pub const P1: u32 = 1;
    /// スロット p2 のハンドラ (レコード解放)
    pub const P2: u32 = 2;
    /// スロット p3 のハンドラ (エントリ削除)
    pub const P3: u32 = 3;
    /// スロット p4 のハンドラ (スロット挿入)
    pub const P4: u32 = 4;
    /// スロット p5 のハンドラ (キー検索)
    pub const P5: u32 = 5;
    /// スロット p6 のハンドラ
    pub const P6: u32 = 6;
    /// スロット p7 のハンドラ
    pub const P7: u32 = 7;
}

/// ハンドラ表を構築する。
pub fn build_script_handler_table() -> ScriptHandlerTable {
    use handler_token::*;
    ScriptHandlerTable {
        slots: [P0, P1, P2, P3, P4, P5, P6, P7],
        field_18: 0,
        field_1c: 0,
        field_20: 0,
        field_24: 0,
        field_30: 1,
        field_31: 1,
        field_32: 0,
    }
}

/// スクリプトへハンドラ表を 2 回登録する。1 回目は (3, 1)、
/// フィールド 32 を 1 にしてから 2 回目は (1, 3)。
pub fn register_script_handlers(register: &mut dyn FnMut(&ScriptHandlerTable, i32, i32)) {
    let mut table = build_script_handler_table();
    register(&table, 3, 1);
    table.field_32 = 1;
    register(&table, 1, 3);
}

/// 対象へそのまま転送する (第 5 引数は使わない)。
pub fn forward_to_target(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    _unused: i32,
    target: &mut dyn FnMut(i32, i32, i32, i32),
) {
    target(a1, a2, a3, a4);
}

/// 所有者オフセットが ID に一致する最初のエントリを削除する。
/// 戻り値は削除できたら真。
pub fn remove_entry_by_id(entries: &mut Vec<i16>, id: i16) -> bool {
    for i in 0..entries.len() {
        if entries[i] == id {
            entries.remove(i);
            return true;
        }
    }
    false
}

/// 空きスロット (0xffff) へ ID を挿入する。戻り値は挿入位置。
pub fn insert_slot_id(slots: &mut [u16], id: u16) -> Option<usize> {
    for i in 0..slots.len() {
        if slots[i] == 0xffff {
            slots[i] = id;
            return Some(i);
        }
    }
    None
}

/// キーエントリ。
#[derive(Clone, Copy, Debug)]
pub struct KeyEntry {
    /// 先頭バイト (一致時に 0 へ戻す)
    pub field_00: u8,
    /// 第 2 バイト (一致時に 0 へ戻す)
    pub field_01: u8,
    /// キー
    pub key: u16,
}

/// キーでエントリを検索する。一致したら先頭 2 バイトを 0 へ
/// 戻してその添字を返し、無ければ要素数を返す。
pub fn find_entry_by_key(entries: &mut [KeyEntry], key: u16) -> i32 {
    let mut i = 0i32;
    while i < entries.len() as i32 {
        let entry = &mut entries[i as usize];
        if entry.key == key {
            entry.field_00 = 0;
            entry.field_01 = 0;
            return i;
        }
        i += 1;
    }
    i
}

/// レコード解放時のサイズ計算。末尾 3 バイトから
/// count = b0 + b1 + b2*4 を作り、(count*2 + 4 + 27) を 16
/// バイト境界へ切り上げて返す。出力ステータスの第 2 バイトは
/// 0 へ戻す。
pub fn agent_record_release_size(tail: &[u8; 3], out_status: &mut [u8]) -> usize {
    let count = tail[0] as usize + tail[1] as usize + tail[2] as usize * 4;
    let scaled = count * 2 + 4;
    let total = scaled + 27;
    out_status[2] = 0;
    total & !0x0f
}

/// 入力レコードの振り分け。種別 4 なら経路 A、それ以外は経路 B
/// を呼び、ステータスと結果バッファのフラグを戻してから、
/// 結果サイズ (バイト 0x0d + 4*バイト 0x0e + バイト 0x0c) から
/// 次レコードまでのオフセットを返す。
pub fn dispatch_input_record(
    vtable: u64,
    record_type: u8,
    record: u64,
    extra: u64,
    status: &mut [u8],
    result: &mut [u8],
    route_a: &mut dyn FnMut(u64, u64, u64),
    route_b: &mut dyn FnMut(u64, u64, u64),
) -> usize {
    if record_type == 4 {
        route_a(vtable, record, extra);
    } else {
        route_b(vtable, record, extra);
    }
    status[2] = 0;
    result[0x0b] &= 0xef;
    result[0x0c] = 0;
    let size = result[0x0d] as usize + 4 * result[0x0e] as usize + result[0x0c] as usize;
    (size * 2 + 0x1f) & !0x0f
}

/// 衝突品質情報。
#[derive(Clone, Copy, Debug)]
pub struct CollisionQuality {
    /// 連続物理を使うかどうか
    pub use_continuous_physics: bool,
    /// 最小分離係数
    pub min_separation: f32,
    /// 追加最小分離係数
    pub min_extra_separation: f32,
    /// TOI 分離係数
    pub toi_separation: f32,
    /// 追加 TOI 分離係数
    pub toi_extra_separation: f32,
    /// 接触維持距離
    pub keep_contact: f32,
}

/// マニフォールドの要約。
#[derive(Clone, Copy, Debug, Default)]
pub struct ManifoldSummary {
    /// 接触点数
    pub num_contact_points: u32,
    /// 頂点数 A
    pub num_verts_a: u32,
    /// 頂点数 B
    pub num_verts_b: u32,
}

/// エージェント 3 処理のシーム群。
pub struct Agent3Seams<'a> {
    /// TOI 処理 (引数 = 許容貫通深さ, 最小分離, TOI 分離)
    pub toi_process: &'a mut dyn FnMut(f32, f32, f32),
    /// T1 時点処理
    pub process_at_t1: &'a mut dyn FnMut(),
    /// マニフォールド処理 (接触点数を更新する)
    pub process_manifold: &'a mut dyn FnMut(&mut ManifoldSummary),
    /// ポテンシャル接触の先頭ポインタ調整
    pub adjust_potential: &'a mut dyn FnMut(u32),
}

/// エージェント 3 の衝突処理 (部分着地)。連続物理では許容貫通
/// 深さの小さい方から最小分離を求め、T1 距離がそれ未満なら
/// TOI 処理を経て T1 処理へ進む。そうでなく T1 距離が接触維持
/// 距離を超え、かつ無効フラグが無ければ分離法線へ T1 距離を
/// 書き込んでマニフォールド処理を行う。それ以外は T1 処理。
/// 戻り値は次レコードまでのオフセットで、エントリ第 2 バイト
/// へ接触点数を書き込む。
#[allow(clippy::too_many_arguments)]
pub fn agent3_process(
    quality: &CollisionQuality,
    dist_at_t1: f32,
    depth_a: f32,
    depth_b: f32,
    separating_normal: &mut [f32; 4],
    agent_flags: u8,
    manifold: &mut ManifoldSummary,
    has_potential: bool,
    entry: &mut [u8],
    seams: &mut Agent3Seams,
) -> usize {
    let mut at_t1 = false;
    if quality.use_continuous_physics {
        let allowed = depth_a.min(depth_b);
        let distance = separating_normal[3];
        let min_separation = (quality.min_separation * allowed)
            .min(quality.min_extra_separation * allowed + distance);
        if !(dist_at_t1 >= min_separation) {
            let toi_separation = (quality.toi_separation * allowed)
                .min(quality.toi_extra_separation * allowed + distance);
            (seams.toi_process)(allowed, min_separation, toi_separation);
            at_t1 = true;
        }
    }
    if !at_t1 {
        if dist_at_t1 > quality.keep_contact && (agent_flags & 0x10) == 0 {
            separating_normal[3] = dist_at_t1;
            if manifold.num_contact_points > 0 {
                (seams.process_manifold)(manifold);
                if manifold.num_contact_points > 0 && has_potential {
                    (seams.adjust_potential)(manifold.num_contact_points);
                }
            }
        } else {
            (seams.process_at_t1)();
        }
    } else {
        (seams.process_at_t1)();
    }
    entry[2] = manifold.num_contact_points as u8;
    let size = (manifold.num_verts_b + manifold.num_contact_points * 4 + manifold.num_verts_a)
        as usize
        * 2
        + 31;
    size & !15
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_and_entries() {
        let mut registrations: Vec<(u8, i32, i32)> = Vec::new();
        register_script_handlers(&mut |t, a, b| registrations.push((t.field_32, a, b)));
        assert_eq!(registrations, vec![(0, 3, 1), (1, 1, 3)]);
        let mut entries = vec![5i16, 7, 5];
        assert!(remove_entry_by_id(&mut entries, 5));
        assert_eq!(entries, vec![7, 5]);
        let mut slots = [0x1111u16, 0xffff, 0x2222];
        assert_eq!(insert_slot_id(&mut slots, 0x3333), Some(1));
        let mut keys = [
            KeyEntry { field_00: 9, field_01: 8, key: 3 },
            KeyEntry { field_00: 7, field_01: 6, key: 4 },
        ];
        assert_eq!(find_entry_by_key(&mut keys, 4), 1);
        assert_eq!(keys[1].field_00, 0);
        assert_eq!(find_entry_by_key(&mut keys, 99), 2);
    }

    #[test]
    fn record_size_math() {
        let mut status = [0u8; 4];
        // count = 1 + 2 + 3*4 = 15; scaled = 34; total = 61 -> align 48
        assert_eq!(agent_record_release_size(&[1, 2, 3], &mut status), 48);
        assert_eq!(status[2], 0);
        let mut result = [0u8; 16];
        result[0x0b] = 0xff;
        result[0x0d] = 2;
        result[0x0e] = 1;
        let mut st = [0u8; 4];
        let offset = dispatch_input_record(
            1,
            4,
            2,
            3,
            &mut st,
            &mut result,
            &mut |_, _, _| {},
            &mut |_, _, _| panic!("wrong route"),
        );
        // size = 2 + 4 = 6; (12 + 31) & !15 = 32
        assert_eq!(offset, 32);
        assert_eq!(result[0x0b], 0xef);
    }

    #[test]
    fn agent3_branches() {
        let quality = CollisionQuality {
            use_continuous_physics: true,
            min_separation: 0.5,
            min_extra_separation: 0.25,
            toi_separation: 0.1,
            toi_extra_separation: 0.2,
            keep_contact: 1.0,
        };
        let mut manifold = ManifoldSummary {
            num_contact_points: 2,
            num_verts_a: 3,
            num_verts_b: 4,
        };
        let mut normal = [0.0, 0.0, 0.0, 0.5];
        let mut entry = [0u8; 4];
        let mut toi_seen: Vec<f32> = Vec::new();
        let mut seams = Agent3Seams {
            toi_process: &mut |_, min_sep, _| toi_seen.push(min_sep),
            process_at_t1: &mut || {},
            process_manifold: &mut |_| {},
            adjust_potential: &mut |_| {},
        };
        // allowed = 2; min_sep = min(1.0, 0.5+0.5)=1.0; dist 0.5 < 1.0 -> TOI
        let offset = agent3_process(
            &quality,
            0.5,
            2.0,
            3.0,
            &mut normal,
            0,
            &mut manifold,
            false,
            &mut entry,
            &mut seams,
        );
        assert_eq!(toi_seen, vec![1.0]);
        assert_eq!(entry[2], 2);
        // size = (4 + 8 + 3)*2 + 31 = 61 -> 48
        assert_eq!(offset, 48);
    }
}
