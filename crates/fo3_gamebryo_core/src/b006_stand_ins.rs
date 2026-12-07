//! B006: 仮の受け皿（stand-in）による行の計算。外部の保持者や呼び出し先は引数で注入する。

/// 16 バイト整列ブロックの複写。原典は SIMD で 2 本を複写し、スカラ 5 個を続けて代入する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block341 {
    pub v00: [f32; 4],
    pub v10: [f32; 4],
    pub f20: f32,
    pub i24: u32,
    pub f28: f32,
    pub i2c: u32,
    pub i30: u32,
}

impl Block341 {
    /// `src` の内容を自身へ複写し、自身への参照を返す。
    pub fn copy_from(&mut self, src: &Block341) -> &mut Block341 {
        *self = *src;
        self
    }
}

/// 参照先レコードの一部フィールド（オフセット 8/12/16/20 に対応）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record353 {
    pub f08: i32,
    pub f0c: i32,
    pub f10: i32,
    pub f14: i8,
}

/// 読み出し結果。`result` は参照先が無い場合 0。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lookup353 {
    pub a: i32,
    pub b: i32,
    pub c: i8,
    pub result: i32,
}

/// 参照先があれば各フィールドを読み出し、無ければすべて 0 を返す。
pub fn read_record_353(src: Option<&Record353>) -> Lookup353 {
    match src {
        Some(r) => Lookup353 {
            a: r.f08,
            b: r.f10,
            c: r.f14,
            result: r.f0c,
        },
        None => Lookup353::default(),
    }
}

/// 問い合わせ 1 件の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QueryEntry118 {
    pub pending: bool,
    pub wait_frames: u32,
    pub visibility: f32,
    pub pixels: u32,
}

/// 問い合わせ 3 件を束ねる所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QueryOwner118 {
    pub entries: [QueryEntry118; 3],
    pub waiting: bool,
    pub visibility: f32,
    pub pixels: u32,
}

impl QueryOwner118 {
    /// 各問い合わせを `poll` で更新し、全件完了時に最大可視度と最小ピクセル数を確定する。
    ///
    /// 最小ピクセル数の初期値は `0x7fffffff`。ピクセル数が 10 未満なら可視度は 1.0 とする。
    pub fn update_queries(&mut self, mut poll: impl FnMut(usize, &mut QueryEntry118)) {
        let mut max_visibility = 0.0f32;
        let mut min_pixels = 0x7fff_ffffu32;
        let mut all_done = true;
        for i in 0..3 {
            if self.entries[i].pending {
                poll(i, &mut self.entries[i]);
                if self.entries[i].pending {
                    self.entries[i].wait_frames += 1;
                    self.waiting = true;
                    all_done = false;
                }
            }
            let e = self.entries[i];
            if e.visibility > 0.0 || e.pixels > 0 {
                if e.pixels < min_pixels {
                    min_pixels = e.pixels;
                }
                if e.visibility > max_visibility {
                    max_visibility = e.visibility;
                }
            }
        }
        if all_done {
            self.waiting = false;
            self.visibility = max_visibility;
            if min_pixels < 10 {
                self.visibility = 1.0;
            }
            self.pixels = min_pixels;
            for e in self.entries.iter_mut() {
                e.visibility = 0.0;
                e.pixels = 0;
            }
        }
    }
}

/// 慣例テーブル 684 のエントリ 1 件。既定構築で両フィールドを 0 にする。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlotEntry684 {
    pub unk00: i32,
    pub unk04: i32,
}

/// 慣例テーブル 684。既定構築では `entries` の各要素を {0, 0} に既定構築し、
/// `unk00` を 0、`ids` の各要素を -1 にする。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotTable684 {
    pub unk00: i32,
    pub entries: [SlotEntry684; 6],
    pub ids: [i32; 6],
}

impl Default for SlotTable684 {
    fn default() -> Self {
        Self {
            unk00: 0,
            entries: [SlotEntry684::default(); 6],
            ids: [-1; 6],
        }
    }
}

/// 色調のタイル 58 枚への一括適用。`value * 255` を各タイルへ設定し、対象外の 19 枚は飛ばす。
///
/// `reset` は適用前に一度だけ呼ぶ。`set_tile(index, alpha)` を対象のインデックスごとに呼ぶ。
/// 管理者が無い場合の判定は呼び出し側で行う。
pub fn apply_tile_alpha(value: f32, reset: impl FnOnce(), mut set_tile: impl FnMut(usize, f32)) {
    reset();
    let t = (value as f64 * 255.0) as f32;
    for i in 0..58usize {
        let key = i as i32 - 14;
        let skip = matches!(key, 0..=5 | 9..=12 | 29 | 35 | 37..=43);
        if skip {
            continue;
        }
        set_tile(i, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_block_341_copies_all_fields_and_returns_self() {
        let src = Block341 {
            v00: [1.0, 2.0, 3.0, 4.0],
            v10: [5.0, 6.0, 7.0, 8.0],
            f20: 9.0,
            i24: 10,
            f28: 11.0,
            i2c: 12,
            i30: 13,
        };
        let mut dst = Block341 {
            v00: [0.0; 4],
            v10: [0.0; 4],
            f20: 0.0,
            i24: 0,
            f28: 0.0,
            i2c: 0,
            i30: 0,
        };
        let r = dst.copy_from(&src);
        assert_eq!(*r, src);
    }

    #[test]
    fn read_record_353_none_gives_zero_outputs() {
        assert_eq!(read_record_353(None), Lookup353::default());
    }

    #[test]
    fn read_record_353_maps_offsets() {
        let rec = Record353 {
            f08: 7,
            f0c: 8,
            f10: 9,
            f14: -3,
        };
        let out = read_record_353(Some(&rec));
        assert_eq!(out.a, 7);
        assert_eq!(out.b, 9);
        assert_eq!(out.c, -3);
        assert_eq!(out.result, 8);
    }

    #[test]
    fn query_owner_118_waits_while_any_entry_pending() {
        let mut owner = QueryOwner118::default();
        owner.entries[1].pending = true;
        owner.update_queries(|_, _| {});
        assert!(owner.waiting);
        assert_eq!(owner.entries[1].wait_frames, 1);
        assert_eq!(owner.visibility, 0.0);
    }

    #[test]
    fn query_owner_118_finalizes_max_visibility_and_min_pixels() {
        let mut owner = QueryOwner118::default();
        owner.entries[0] = QueryEntry118 {
            pending: false,
            wait_frames: 0,
            visibility: 0.4,
            pixels: 50,
        };
        owner.entries[2] = QueryEntry118 {
            pending: false,
            wait_frames: 0,
            visibility: 0.7,
            pixels: 30,
        };
        owner.update_queries(|_, _| {});
        assert!(!owner.waiting);
        assert_eq!(owner.visibility, 0.7);
        assert_eq!(owner.pixels, 30);
        assert!(owner.entries.iter().all(|e| e.visibility == 0.0 && e.pixels == 0));
    }

    #[test]
    fn query_owner_118_small_pixel_count_forces_full_visibility() {
        let mut owner = QueryOwner118::default();
        owner.entries[0] = QueryEntry118 {
            pending: false,
            wait_frames: 0,
            visibility: 0.2,
            pixels: 4,
        };
        owner.update_queries(|_, _| {});
        assert_eq!(owner.visibility, 1.0);
        assert_eq!(owner.pixels, 4);
    }

    #[test]
    fn query_owner_118_polls_pending_entry_and_uses_result() {
        let mut owner = QueryOwner118::default();
        owner.entries[0].pending = true;
        owner.update_queries(|i, e| {
            assert_eq!(i, 0);
            e.pending = false;
            e.visibility = 0.5;
            e.pixels = 100;
        });
        assert!(!owner.waiting);
        assert_eq!(owner.visibility, 0.5);
        assert_eq!(owner.pixels, 100);
    }

    #[test]
    fn slot_table_684_ids_default_to_minus_one() {
        let t = SlotTable684::default();
        assert_eq!(t.unk00, 0);
        assert_eq!(t.ids, [-1; 6]);
    }

    #[test]
    fn slot_table_684_entries_default_to_zero() {
        let t = SlotTable684::default();
        assert_eq!(t.entries.len(), 6);
        assert_eq!(t.entries, [SlotEntry684::default(); 6]);
        assert!(t
            .entries
            .iter()
            .all(|e| e.unk00 == 0 && e.unk04 == 0));
    }

    #[test]
    fn apply_tile_alpha_skips_19_slots_and_scales_value() {
        let mut reset_calls = 0;
        let mut set: Vec<(usize, f32)> = Vec::new();
        apply_tile_alpha(
            0.5,
            || reset_calls += 1,
            |i, a| set.push((i, a)),
        );
        assert_eq!(reset_calls, 1);
        assert_eq!(set.len(), 58 - 19);
        assert!(set.iter().all(|&(_, a)| a == 127.5));
        for skipped in [14usize, 19, 23, 26, 43, 49, 51, 57] {
            assert!(!set.iter().any(|&(i, _)| i == skipped), "index {skipped}");
        }
        assert!(set.iter().any(|&(i, _)| i == 0));
        assert!(set.iter().any(|&(i, _)| i == 20));
    }
}
