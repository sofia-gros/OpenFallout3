//! マップマーカー (XMRK 配置) のローダーから VM への受け渡し (S-TP-1)。
//!
//! 原典ではマップマーカーは配置参照そのもので、ShowMap
//! (ScriptFunction テーブル idx 85) はその表示状態を立てる。
//! 本ポートでは静的情報 (位置・種別・所属セル) をローダーが
//! [`MapMarkerBuild`] として記録し、マージ側が
//! [`GameState::apply_map_marker_builds`] で VM の登録表
//! (`ScriptVm::map_markers`) へ写す。表示・発見の実行時状態は
//! VM 側の別集合が持つため、再登録で状態は消えない
//! (`ScriptVm::register_map_marker` の規約)。
//!
//! 表示名は当面 REFR の EDID を使う: `fo3_esm::RefrRecord` は
//! マーカーの FULL / FNAM をまだ抽出していない (VM 側
//! `VmMapMarker` のシーム注記と同じ)。FULL 抽出後に差し替える。

use fo3_esm::FormId;

use crate::GameState;

/// マップマーカー配置 1 件分の静的情報 (初期無効を含む全配置分)。
///
/// スクリプト登録 (`crate::loader::ScriptRegistration`) と同じく、
/// 記録は描画・物理の除外より前に配置の存在そのものへ紐づく:
/// 初期無効のマーカーも Enable 後に ShowMap の対象になりうるため、
/// 有効状態によらず記録する。
#[derive(Clone, Debug, PartialEq)]
pub struct MapMarkerBuild {
    /// 所属セル FormID (ストリーミングのマージ側の絞り込み用)。
    pub cell_id: u32,
    /// 配置 (REFR) の FormID。ShowMap の引数が指す ID。
    pub refr_id: u32,
    /// 表示名 (当面は REFR の EDID。モジュール冒頭のシーム参照)。
    pub name: String,
    /// ワールド空間位置 (X, Y, Z)。
    pub position: [f32; 3],
    /// マーカー種別 (TNAM 先頭バイト。アイコン選択用)。
    pub marker_type: Option<u16>,
    /// 室内セルのマーカーか (ファストトラベル可否の判定に使う)。
    pub is_interior: bool,
}

impl MapMarkerBuild {
    /// セルと配置レコードから静的情報を組み立てる。
    /// ローダーの記録と検証側の再構成で同じ組み立てを使う
    /// (`ScriptRegistration::from_refr` と同じ形)。
    pub fn from_refr(cell: &fo3_esm::CellRecord, refr: &fo3_esm::RefrRecord) -> Self {
        Self {
            cell_id: cell.form_id.0,
            refr_id: refr.form_id.0,
            name: refr.edid.clone(),
            position: refr.position,
            marker_type: refr.map_marker_type,
            is_interior: cell.is_interior(),
        }
    }
}

impl GameState {
    /// ローダーが記録したマップマーカー静的情報を VM へ登録する
    /// (S-TP-1)。登録は静的情報の写しのみで、表示・発見の実行時
    /// 状態には触れない。
    pub fn apply_map_marker_builds(&mut self, builds: &[MapMarkerBuild]) {
        for build in builds {
            self.vm.register_map_marker(
                FormId(build.refr_id),
                fo3_script::VmMapMarker {
                    name: build.name.clone(),
                    position: build.position,
                    marker_type: build.marker_type,
                    cell_id: FormId(build.cell_id),
                    is_interior: build.is_interior,
                },
            );
        }
    }
}
