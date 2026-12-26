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

/// ゲーム時刻 (`GameHour`, 0..24) から天候イメージスペース配列の時刻帯スロット (0..=3) を返す。
/// 0 = Sunrise (5..8), 1 = Day (8..18), 2 = Sunset (18..21), 3 = Night (21..5)。
pub fn weather_time_slot(game_hour: f32) -> usize {
    let h = game_hour.rem_euclid(24.0);
    if (5.0..8.0).contains(&h) {
        0
    } else if (8.0..18.0).contains(&h) {
        1
    } else if (18.0..21.0).contains(&h) {
        2
    } else {
        3
    }
}

/// セルの基礎イメージスペース FormID を解決する (`Cell::FUN_004d5690` 完全 3 段階; 07節 U10 是正)。
/// 1. セル自身の `xcim`
/// 2. 屋外セルなら天候時刻帯のイメージスペース `weather_imgs`
/// 3. 既定レコード (`DefaultImageSpaceInterior` / `DefaultImageSpaceExterior`)
pub fn resolve_base_image_space_with_weather(
    xcim: Option<FormId>,
    interior: bool,
    weather_imgs: Option<FormId>,
) -> FormId {
    if let Some(fid) = xcim {
        return fid;
    }
    if !interior {
        if let Some(wfid) = weather_imgs {
            return wfid;
        }
    }
    if interior {
        DEFAULT_IMAGESPACE_INTERIOR
    } else {
        DEFAULT_IMAGESPACE_EXTERIOR
    }
}

/// セルの基礎イメージスペース FormID を解決する (後方互換ラッパ)。
pub fn resolve_base_image_space(xcim: Option<FormId>, interior: bool) -> FormId {
    resolve_base_image_space_with_weather(xcim, interior, None)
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
