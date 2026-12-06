//! 照明プロパティの保存・アルファ適用と、水面色合い・ライト色・
//! パスエントリ構築の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// ストリーム保存の操作記録。
#[derive(Debug, Clone, PartialEq)]
pub enum SaveOp {
    /// 基底クラスの保存。
    Base,
    /// 型値の保存。
    Type(u32),
    /// 名前文字列の保存。
    Name(String),
    /// フォグ色合いの保存。
    FogTint([f32; 3]),
}

/// オブジェクトをストリームへ保存する順序モデル。
///
/// 基底保存 → 型 → 名前 → フォグ色合いの順に記録シームへ渡す。
pub fn save_object_to_stream<Sink>(object_type: u32, name: &str, fog_tint: [f32; 3], sink: &mut Sink)
where
    Sink: FnMut(SaveOp),
{
    sink(SaveOp::Base);
    sink(SaveOp::Type(object_type));
    sink(SaveOp::Name(name.to_string()));
    sink(SaveOp::FogTint(fog_tint));
}

/// ビット設定シームの対象。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitTarget {
    /// フラグ配列の添字 0。
    Flags0,
    /// フラグ配列の添字 1。
    Flags1,
}

/// アルファプロパティ作成まわりの操作記録。
#[derive(Debug, Clone, PartialEq)]
pub enum AlphaOp {
    /// ビットを設定する。
    SetBit {
        /// 対象フラグ。
        target: BitTarget,
        /// マスク。
        mask: u32,
    },
    /// 既存プロパティを取り外す。
    DetachOld,
    /// 新規アルファの第 1 設定値。
    ConfigureFirst(u32),
    /// 新規アルファの第 2 設定値。
    ConfigureSecond(u32),
    /// 新規アルファのフラグ値（合成済み）。
    AlphaFlags(u16),
    /// 新規アルファの閾値。
    AlphaThreshold(u8),
    /// 新規アルファを取り付ける。
    Attach,
    /// ジオメトリへ更新を通知する。
    NotifyUpdate,
}

/// ジオメトリデータ側の読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct AlphaGeometryView {
    /// 付随ポインタがあるか。
    pub has_attached: bool,
    /// もう一方の付随ポインタがあるか。
    pub has_second: bool,
    /// 仮想呼び出し 30 番が真を返すか。
    pub virt30: bool,
    /// スキン用 RTTI と一致するか（一致したら処理しない）。
    pub rtti_matches_global: bool,
    /// データがあるか。
    pub has_data: bool,
    /// データのフラグ。
    pub data_flags: u16,
    /// データの閾値。
    pub data_threshold: u8,
    /// 添字 0 のプロパティが付いているか。
    pub has_property0: bool,
}

/// アルファプロパティをジオメトリへ適用する。
///
/// 付随ポインタがありフラグ 0x20 が未設定なら設定する。第 2 ポインタ
/// があればフラグ 2 を設定する。仮想呼び出しが真で RTTI が全体用と
/// 異なり、データのフラグ条件 ((flags & 0x1e) == 0xc かつ
/// (flags & 0x1e0) == 0) を満たす場合に限り、新規アルファを作って
/// 取り付ける。常に戻り値は true。
pub fn apply_alpha_property<Sink>(
    property_flags: [u32; 2],
    geometry: &AlphaGeometryView,
    sink: &mut Sink,
) -> bool
where
    Sink: FnMut(AlphaOp),
{
    if geometry.has_attached && (property_flags[1] & 0x20) == 0 {
        sink(AlphaOp::SetBit {
            target: BitTarget::Flags1,
            mask: 0x20,
        });
    }
    if geometry.has_second {
        sink(AlphaOp::SetBit {
            target: BitTarget::Flags0,
            mask: 2,
        });
    }
    if geometry.virt30 && !geometry.rtti_matches_global && geometry.has_data {
        let flags = geometry.data_flags;
        if (flags & 0x1e) == 0xc && (flags & 0x1e0) == 0 {
            if geometry.has_property0 {
                sink(AlphaOp::DetachOld);
            }
            sink(AlphaOp::ConfigureFirst((flags as u32) & 0xffff_ff01));
            sink(AlphaOp::ConfigureSecond(((flags >> 9) & 1) as u32));
            let mut alpha_flags: u16 = 0;
            alpha_flags = (alpha_flags & 0xfe01) | (flags & 0x1e0);
            alpha_flags ^= (alpha_flags ^ flags) & 0x1c00;
            sink(AlphaOp::AlphaFlags(alpha_flags));
            sink(AlphaOp::AlphaThreshold(geometry.data_threshold));
            sink(AlphaOp::Attach);
            sink(AlphaOp::NotifyUpdate);
            sink(AlphaOp::SetBit {
                target: BitTarget::Flags1,
                mask: 0x80000,
            });
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_order_is_fixed() {
        let mut ops = Vec::new();
        save_object_to_stream(9, "abc", [0.1, 0.2, 0.3], &mut |op| ops.push(op));
        assert_eq!(
            ops,
            vec![
                SaveOp::Base,
                SaveOp::Type(9),
                SaveOp::Name("abc".to_string()),
                SaveOp::FogTint([0.1, 0.2, 0.3]),
            ]
        );
    }

    #[test]
    fn alpha_property_flag_synthesis() {
        let geom = AlphaGeometryView {
            has_attached: false,
            has_second: false,
            virt30: true,
            rtti_matches_global: false,
            has_data: true,
            data_flags: 0x100c,
            data_threshold: 77,
            has_property0: true,
        };
        let mut ops = Vec::new();
        let r = apply_alpha_property([0, 0], &geom, &mut |op| ops.push(op));
        assert!(r);
        // (0 & 0xfe01) | (0x100c & 0x1e0 = 0) = 0;
        // 0 ^ ((0 ^ 0x100c) & 0x1c00 = 0x1000) = 0x1000。
        assert!(ops.contains(&AlphaOp::AlphaFlags(0x1000)));
        assert!(ops.contains(&AlphaOp::AlphaThreshold(77)));
        assert!(ops.contains(&AlphaOp::SetBit {
            target: BitTarget::Flags1,
            mask: 0x80000,
        }));
    }
}
