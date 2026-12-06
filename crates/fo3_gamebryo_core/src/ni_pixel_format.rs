//! ピクセル形式のマスク計算、バイト順入れ替え、保留テーブル解放、
//! 設定適用、全域エイリアス解放のモデル。
//!
//! コンポーネントマスク: 4 つのコンポーネント記述子を先頭から走査し、
//! 指定種別に一致した時点で、そのコンポーネントより前のビット幅合計を
//! シフト量としてマスクを作る。マスクは「ビット幅 - 1」から降順に
//! 1 << bit を加算して組み立て、+1 してからシフトする。形式フラグの
//! ビット 0 が立っていればそのまま返し、立っていなければ 4 バイトを
//! 先頭 2 バイトだけ入れ替える形でバイト反転し、
//! 32 - 総ビット数 だけ右シフトして返す。一致が無ければ 0。
//! ビット幅 0 のコンポーネントに一致した場合は即座に 0 を返す。
//!
//! バイト四つ組入れ替え: 要素ごとに [b0,b1,b2,b3] -> [b3,b2,b1,b0]。
//! 件数 0 では何もしない。
//!
//! 保留テーブル解放: 10 スロット (4 バイト間隔で 40 バイト) を走査し、
//! 非空スロットは参照カウンタを減らし、0 になったら解放呼び出しを
//! 行い、スロットを空にする。減算・解放は名前付きシーム。
//!
//! 設定適用: 設定構造体を全域設定へコピーし、全域オブジェクト
//! スロット 10 個をすべて空にする。
//!
//! 全域エイリアス解放: 全域エイリアスポインタを解放シームへ渡し、
//! その後ポインタを空にする。

/// ピクセル形式の 1 コンポーネント記述子。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelComponent {
    /// コンポーネント種別。
    pub component: i32,
    /// 表現種別 (マスク計算では未使用)。
    pub representation: i32,
    /// コンポーネント当たりビット数。
    pub bits_per_component: u8,
    /// 符号付きか (マスク計算では未使用)。
    pub signed: bool,
}

/// ピクセル形式 (マスク計算に必要な部分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelFormat {
    /// フラグ (ビット 0 がバイト順の扱いを決める)。
    pub flags: u8,
    /// ピクセル当たり総ビット数。
    pub bits_per_pixel: u8,
    /// コンポーネント記述子 4 個。
    pub components: [PixelComponent; 4],
}

impl PixelFormat {
    /// 指定コンポーネントのマスクを返す。
    pub fn component_mask(&self, component: i32) -> u32 {
        let mut shift: u32 = 0;
        for i in 0..4 {
            if self.components[i].component == component {
                let bpc = self.components[i].bits_per_component;
                let mut mask: u32 = 0;
                let mut bit: i32 = bpc as i32 - 1;
                if bpc == 0 {
                    return 0;
                }
                while bit != 0 {
                    mask = mask.wrapping_add(1u32 << (bit as u32));
                    bit -= 1;
                }
                mask = (mask + 1) << shift;
                if self.flags & 1 != 0 {
                    return mask;
                }
                let mut bytes = mask.to_ne_bytes();
                for i_byte in 0..2 {
                    let tmp = bytes[i_byte];
                    bytes[i_byte] = bytes[3 - i_byte];
                    bytes[3 - i_byte] = tmp;
                }
                let mask = u32::from_ne_bytes(bytes);
                return mask >> (32 - self.bits_per_pixel as u32);
            }
            shift += self.components[i].bits_per_component as u32;
        }
        0
    }
}

/// 4 バイト要素列の各要素のバイト順を反転する。
pub fn swap_byte_quad_words(quads: &mut [[u8; 4]]) {
    for q in quads.iter_mut() {
        let t = q[3];
        let c = q[0];
        q[0] = t;
        q[3] = c;
        let t = q[2];
        let c = q[1];
        q[1] = t;
        q[2] = c;
    }
}

/// 保留テーブルの 1 オブジェクト (参照カウンタのみモデル化)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PendingObject {
    /// 参照カウンタ。
    pub ref_count: i32,
    /// 解放呼び出しを受けた回数。
    pub release_calls: u32,
}

/// 保留テーブル (10 スロット) を解放する。
/// 戻り値は解放呼び出し (参照が 0 になった) の回数。
pub fn release_pending_table(table: &mut [Option<PendingObject>; 10]) -> u32 {
    let mut releases = 0u32;
    for slot in table.iter_mut() {
        if let Some(obj) = slot.as_mut() {
            obj.ref_count -= 1;
            if obj.ref_count == 0 {
                obj.release_calls += 1;
                releases += 1;
            }
            *slot = None;
        }
    }
    releases
}

/// 適用される設定 (不透明なコピー対象としてモデル化)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RendererSettings {
    /// 設定ワード列 (コピー計算のみが対象)。
    pub words: [u32; 8],
}

/// 設定を全域へ適用し、全域オブジェクトスロット 10 個を空にする。
pub fn apply_settings(
    global_settings: &mut RendererSettings,
    global_objects: &mut [Option<u32>; 10],
    settings: &RendererSettings,
) {
    *global_settings = *settings;
    for slot in global_objects.iter_mut() {
        *slot = None;
    }
}

/// 全域エイリアスを解放シームで解放し、ポインタを空にする。
pub fn free_global_alias(alias: &mut Option<u32>, free: &mut dyn FnMut(u32)) {
    if let Some(value) = *alias {
        free(value);
    }
    *alias = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(flags: u8, bpp: u8, comps: [(i32, u8); 4]) -> PixelFormat {
        let mut components = [PixelComponent::default(); 4];
        for (i, (c, b)) in comps.iter().enumerate() {
            components[i].component = *c;
            components[i].bits_per_component = *b;
        }
        PixelFormat { flags, bits_per_pixel: bpp, components }
    }

    #[test]
    fn mask_first_component_flag_set() {
        // 種別0, 8bit, shift 0: mask = ((1<<7)+...+(1<<1) + 1) << 0 = 0xff
        let f = fmt(1, 32, [(0, 8), (1, 8), (2, 8), (3, 8)]);
        assert_eq!(f.component_mask(0), 0xff);
    }

    #[test]
    fn mask_second_component_shifted() {
        // 種別1: shift = 8, mask = 0xff << 8
        let f = fmt(1, 32, [(0, 8), (1, 8), (2, 8), (3, 8)]);
        assert_eq!(f.component_mask(1), 0xff00);
    }

    #[test]
    fn mask_five_bit_component() {
        // 5bit: mask bits = (1<<4)+(1<<3)+(1<<2)+(1<<1) + 1 = 31
        let f = fmt(1, 16, [(0, 5), (1, 5), (2, 5), (3, 1)]);
        assert_eq!(f.component_mask(0), 31);
        assert_eq!(f.component_mask(1), 31 << 5);
    }

    #[test]
    fn mask_missing_component_is_zero() {
        let f = fmt(1, 32, [(0, 8), (1, 8), (2, 8), (3, 8)]);
        assert_eq!(f.component_mask(9), 0);
    }

    #[test]
    fn mask_zero_bpc_returns_zero() {
        let f = fmt(1, 32, [(0, 0), (1, 8), (2, 8), (3, 8)]);
        assert_eq!(f.component_mask(0), 0);
    }

    #[test]
    fn mask_byte_reversed_when_flag_clear() {
        // flag 0: mask 0x0000ff00 (種別1) のバイト列 [00,ff,00,00] (LE) の
        // 先頭2バイトを反転 -> [00,ff,00,00] の index0<->3, 1<->2 交換で
        // バイト列は [00,00,ff,00] = 0x00ff0000, >> (32-32)=0 -> 0x00ff0000
        let f = fmt(0, 32, [(0, 8), (1, 8), (2, 8), (3, 8)]);
        assert_eq!(f.component_mask(1), 0x00ff_0000);
    }

    #[test]
    fn swap_quads_reverses_each() {
        let mut q = [[1, 2, 3, 4], [10, 20, 30, 40]];
        swap_byte_quad_words(&mut q);
        assert_eq!(q, [[4, 3, 2, 1], [40, 30, 20, 10]]);
    }

    #[test]
    fn pending_table_releases_only_at_zero() {
        let mut table: [Option<PendingObject>; 10] = [None; 10];
        table[0] = Some(PendingObject { ref_count: 1, release_calls: 0 });
        table[3] = Some(PendingObject { ref_count: 2, release_calls: 0 });
        let releases = release_pending_table(&mut table);
        assert_eq!(releases, 1);
        assert!(table.iter().all(|s| s.is_none()));
    }

    #[test]
    fn apply_settings_copies_and_clears() {
        let mut g = RendererSettings::default();
        let mut objs: [Option<u32>; 10] = [Some(7); 10];
        let s = RendererSettings { words: [1, 2, 3, 4, 5, 6, 7, 8] };
        apply_settings(&mut g, &mut objs, &s);
        assert_eq!(g, s);
        assert!(objs.iter().all(|o| o.is_none()));
    }

    #[test]
    fn free_alias_calls_free_and_nulls() {
        let mut alias = Some(42u32);
        let mut freed = Vec::new();
        free_global_alias(&mut alias, &mut |v| freed.push(v));
        assert_eq!(freed, vec![42]);
        assert_eq!(alias, None);
    }
}
