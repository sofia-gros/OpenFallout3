//! # 基礎イメージスペース解決 (Step 18 / Step 19)
//!
//! 原典 `Cell::FUN_004d5690` (f3_decomp `f3blk_004c0000_o2.cpp`、
//! STEP18A-REPORT.md §1b で転記) の解決順:
//!
//! 1. セル自身の XCIM
//! 2. (屋外なら) ワールドスペースのイメージスペース
//! 3. 内装なら DefaultImageSpaceInterior (0x00000160)、
//!    屋外なら DefaultImageSpaceExterior (0x00000161)
//!
//! 原典に「イメージスペース無し」の状態は存在しない。旧実装は XCIM が
//! 無いセルで基礎なし (= PostParams の恒等既定値) に落ち、ストリーミング
//! 経路では前セルの基礎が残る場合もあった。
//!
//! 手順 2 は FO3 のデータでは気候 → 天候の時刻帯イメージスペース
//! (WTHR の `\x00IAD`..\x03IAD`、fo3_esm `WeatherRecord::image_spaces`)
//! へ行き着くが、本作では天候イメージスペース連鎖に消費者がおらず
//! 未配線のため到達しない (シーム S18D-4)。屋外セルは XCIM が無ければ
//! 手順 3 の DefaultImageSpaceExterior へ落ちる。

use fo3_esm::FormId;

/// DefaultImageSpaceInterior (Fallout3.esm の IMGS レコード)。
/// 実測 (Fallout3.esm): DNAM[0..15] = [0.9, 7.0, 2.0, 1.0, 1.0, 1.0,
/// 2.0, 0.35, 1.0, 0.0, 0.0, 1.5, 1.5, 1.0, 1.0]、tint = (1, 1, 1, 0)。
pub const DEFAULT_IMAGESPACE_INTERIOR: FormId = FormId(0x0000_0160);

/// DefaultImageSpaceExterior (Fallout3.esm の IMGS レコード)。
/// 実測 (Fallout3.esm): DNAM[0..15] = [0.9, 8.0, 2.0, 1.2, 1.2, 1.0,
/// 1.5, 0.35, 1.15, 0.0, 0.0, 1.3, 1.3, 1.2, 0.03]、tint 量 ≒ 0。
pub const DEFAULT_IMAGESPACE_EXTERIOR: FormId = FormId(0x0000_0161);

/// セルの基礎イメージスペース FormID を解決する。
///
/// `xcim` はセル自身の XCIM (無ければ None)、`interior` はセルの
/// 内装フラグ (CELL DATA bit0)。XCIM があればそれを返し、無ければ
/// 内装/屋外で既定レコードへ落とす (モジュール冒頭の解決順 1 と 3。
/// 解決順 2 のワールドスペース側はシーム S18D-4 のため未配線)。
pub fn resolve_base_image_space(xcim: Option<FormId>, interior: bool) -> FormId {
    if let Some(fid) = xcim {
        return fid;
    }
    if interior {
        DEFAULT_IMAGESPACE_INTERIOR
    } else {
        DEFAULT_IMAGESPACE_EXTERIOR
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xcim_wins_over_default() {
        let xcim = FormId(0x0001_4B9F); // VaultImageSpace01
        assert_eq!(resolve_base_image_space(Some(xcim), true), xcim);
        assert_eq!(resolve_base_image_space(Some(xcim), false), xcim);
    }

    #[test]
    fn no_xcim_interior_falls_back_to_default_interior() {
        assert_eq!(
            resolve_base_image_space(None, true),
            FormId(0x0000_0160),
            "内装の既定は DefaultImageSpaceInterior"
        );
    }

    #[test]
    fn no_xcim_exterior_falls_back_to_default_exterior() {
        assert_eq!(
            resolve_base_image_space(None, false),
            FormId(0x0000_0161),
            "屋外の既定は DefaultImageSpaceExterior"
        );
    }
}
