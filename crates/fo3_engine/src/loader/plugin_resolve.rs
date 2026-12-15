//! マルチマスター セル本体解決の材料 (Step 19 第 3 スライス、S19-1 解消)。
//!
//! 従来、セル本体の読み込み (`finder::find_cells_for_target` とドア遷移)
//! は `Fallout3.esm` 固定開封で、DLC や他マスターのセルには到達でき
//! なかった。本モジュールは Step 19 第 1 スライスの索引と同じ意味論
//! (ロードオーダー＋全体化＋後勝ち) で「EDID → 所有プラグイン」を
//! 解決し、単一ファイルから読んだセル本体を全体空間へ変換する。
//!
//! 解決材料 (ロードオーダーと全プラグインの `scan_cell_index` 結果)
//! はデータディレクトリ単位でプロセス内に保持する。走査はヘッダー
//! 単位で軽量だが (実測: GOTY 全 6 マスターで約 2.5 秒)、ストリーマー
//! のグリッド読みが同じディレクトリへ何度も問い合わせるため、再走査
//! を避ける。再走査しない代わりに、実行中にプラグイン集合が変わる
//! ことは想定しない (本体のロードオーダーも起動時に固定される)。
//!
//! 参照元: `fo3_esm::cell_index` (索引の意味論と原典根拠)、
//! `fo3_esm::LoadOrder::globalize` (ローカル→全体空間の変換規則)

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use fo3_esm::{
    CellRecord, EsmReader, FormId, LandRecord, LoadOrder, PluginInfo, RawCellScan, RefrRecord,
};

/// 1 データディレクトリ分の解決材料。
pub struct PluginResolution {
    /// 発見したロードオーダー (`scans` と同じ順序)。
    pub order: LoadOrder,
    /// プラグインごとのセル走査結果 (ローカル空間)。
    scans: Vec<RawCellScan>,
}

/// EDID で解決したセルの所在。
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedCell {
    /// 所有プラグインのロードオーダー位置。
    pub plugin: usize,
    /// セルの FormID (全体空間)。
    pub form_id: FormId,
    /// 室内セルか。
    pub interior: bool,
    /// 所属ワールドスペースの FormID (全体空間、屋外セルのみ)。
    pub worldspace: Option<FormId>,
    /// 所属ワールドスペースの FormID (所有プラグインのローカル空間)。
    /// 同じファイル内でワールド本体を引くために使う。
    pub worldspace_local: Option<FormId>,
    /// 屋外グリッド座標。
    pub grid: Option<(i32, i32)>,
}

/// EDID で解決したワールドスペースの所在。
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedWorld {
    /// 所有プラグインのロードオーダー位置。
    pub plugin: usize,
    /// ワールドスペースの FormID (全体空間)。
    pub form_id: FormId,
}

impl PluginResolution {
    /// 単一プラグインだけからなる解決材料 (ロードオーダー発見が
    /// できない場合のフォールバック。従来の `Fallout3.esm` 単独
    /// 読み込みと等価)。
    pub fn single_plugin(path: &Path) -> Option<Self> {
        let info = PluginInfo::from_path(path).ok()?;
        let order = LoadOrder::new(vec![info]).ok()?;
        let mut reader = EsmReader::open(path).ok()?;
        let scan = reader.scan_cell_index().ok()?;
        Some(Self {
            order,
            scans: vec![scan],
        })
    }

    /// セル EDID の勝ちコピーの所在を返す (後勝ち: より後の
    /// プラグインに同 EDID のセルがあればそちらが勝つ。索引の
    /// FormID 後勝ちと同じ意味論を EDID 引きにも適用したもの)。
    pub fn cell_by_edid(&self, edid: &str) -> Option<ResolvedCell> {
        let mut found = None;
        for (plugin, scan) in self.scans.iter().enumerate() {
            for cell in &scan.cells {
                if cell.edid.eq_ignore_ascii_case(edid) {
                    // 全体化できないセルは索引の取り込みと同じく読み飛ばす
                    if let Some(form_id) = self.order.globalize(plugin, cell.form_id) {
                        found = Some(ResolvedCell {
                            plugin,
                            form_id,
                            interior: cell.interior,
                            worldspace: cell
                                .worldspace
                                .and_then(|w| self.order.globalize(plugin, w)),
                            worldspace_local: cell.worldspace,
                            grid: cell.grid,
                        });
                    }
                }
            }
        }
        found
    }

    /// セル FormID (全体空間) の所在を返す (後勝ち)。
    ///
    /// 索引 (`loader::resolve_cell`) が全体空間 ID で引いたレコードと
    /// 同じ記録を、本体読み側の走査材料から引くための窓口。索引で
    /// 引けても本体読み側に実在しないレコード (材料の構築元が索引と
    /// 食い違う場合) を、再構築対象から外す判定に使う。
    pub fn cell_by_id(&self, global: FormId) -> Option<ResolvedCell> {
        let mut found = None;
        for (plugin, scan) in self.scans.iter().enumerate() {
            for cell in &scan.cells {
                // 全体化できないセルは索引の取り込みと同じく読み飛ばす
                if let Some(form_id) = self.order.globalize(plugin, cell.form_id) {
                    if form_id == global {
                        found = Some(ResolvedCell {
                            plugin,
                            form_id,
                            interior: cell.interior,
                            worldspace: cell
                                .worldspace
                                .and_then(|w| self.order.globalize(plugin, w)),
                            worldspace_local: cell.worldspace,
                            grid: cell.grid,
                        });
                    }
                }
            }
        }
        found
    }

    /// 指定ワールドスペース (全体空間 FormID) のコピーを持つ全
    /// プラグインと、各ファイル内での EDID をロードオーダー順に返す。
    /// ワールドのセル内容はコピーを持つ全プラグインの合算が実体で
    /// ある (各 DLC が Wasteland の WRLD コピーを持ち、セルを追加・
    /// 上書きする。実測: 全 6 プラグインが Wasteland コピーを保持し、
    /// 屋外セルは Fallout3 38,464 件 + DLC 側 248 件)。
    pub fn world_copies(&self, global: FormId) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        for (plugin, scan) in self.scans.iter().enumerate() {
            for world in &scan.worldspaces {
                if self.order.globalize(plugin, world.form_id) == Some(global) {
                    out.push((plugin, world.edid.clone()));
                }
            }
        }
        out
    }

    /// ワールドに属する屋外セルの相異なる全体空間 ID の総数
    /// (全プラグイン合算)。`read_cells_in_world_region` の一括返却
    /// 規則 (25 件以下は中心無視で全件) をマージ後の集合へ適用
    /// するかの判定に使う。
    pub fn world_exterior_cell_count(&self, global: FormId) -> usize {
        let mut set = HashSet::new();
        for (plugin, scan) in self.scans.iter().enumerate() {
            for cell in &scan.cells {
                if cell.interior {
                    continue;
                }
                let Some(world) = cell.worldspace else {
                    continue;
                };
                if self.order.globalize(plugin, world) != Some(global) {
                    continue;
                }
                if let Some(global_cell) = self.order.globalize(plugin, cell.form_id) {
                    set.insert(global_cell);
                }
            }
        }
        set.len()
    }

    /// ワールドスペース EDID の勝ちコピーの所在を返す (後勝ち)。
    pub fn world_by_edid(&self, edid: &str) -> Option<ResolvedWorld> {
        let mut found = None;
        for (plugin, scan) in self.scans.iter().enumerate() {
            for world in &scan.worldspaces {
                if world.edid.eq_ignore_ascii_case(edid) {
                    if let Some(form_id) = self.order.globalize(plugin, world.form_id) {
                        found = Some(ResolvedWorld { plugin, form_id });
                    }
                }
            }
        }
        found
    }

    /// 指定プラグイン内でのワールドスペース (ローカル FormID) の
    /// EDID を引く。屋外セルの近傍読みで、セルと同じファイルから
    /// ワールド本体を EDID で検索するために使う。
    pub fn world_edid(&self, plugin: usize, local_world: FormId) -> Option<&str> {
        self.scans
            .get(plugin)?
            .worldspaces
            .iter()
            .find(|w| w.form_id == local_world)
            .map(|w| w.edid.as_str())
    }

    /// プラグインファイルのパス。
    pub fn plugin_path(&self, plugin: usize) -> Option<&Path> {
        self.order.plugins().get(plugin).map(|p| p.path.as_path())
    }

    /// `Fallout3.esm` のロードオーダー位置 (LTEX 表の所有者)。
    pub fn base_plugin(&self) -> Option<usize> {
        self.order.index_of("Fallout3.esm")
    }
}

/// データディレクトリから解決材料を構築する。
fn build_resolution(data_dir: &Path) -> Option<PluginResolution> {
    let order = LoadOrder::discover(data_dir).ok()?;
    if order.is_empty() {
        return None;
    }
    let mut scans = Vec::with_capacity(order.plugins().len());
    for plugin in order.plugins() {
        let mut reader = EsmReader::open(&plugin.path).ok()?;
        scans.push(reader.scan_cell_index().ok()?);
    }
    Some(PluginResolution { order, scans })
}

/// データディレクトリ単位で保持される解決材料。
fn resolution_cache() -> &'static Mutex<HashMap<PathBuf, Arc<PluginResolution>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Arc<PluginResolution>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// データディレクトリの解決材料を取得する (構築済みなら保持分を返す)。
///
/// ロードオーダーが発見できない場合は `Fallout3.esm` 単独の材料へ
/// 倒し、それも無ければ `None`。
pub fn resolution_for(data_dir: &Path) -> Option<Arc<PluginResolution>> {
    let key = data_dir.to_path_buf();
    if let Some(res) = resolution_cache().lock().unwrap().get(&key) {
        return Some(res.clone());
    }
    let built = build_resolution(data_dir)
        .or_else(|| PluginResolution::single_plugin(&data_dir.join("Fallout3.esm")))?;
    let arc = Arc::new(built);
    resolution_cache()
        .lock()
        .unwrap()
        .insert(key, arc.clone());
    Some(arc)
}

/// 全体空間 FormID を、指定プラグインのファイル内ローカル空間へ
/// 戻す ([`LoadOrder::globalize`] の逆変換)。
///
/// ドア遷移先 REFR のように「全体空間でしか知らない ID」を所有
/// プラグインのファイル内で検索する際に使う。変換規則は globalize
/// と対称で、所有プラグイン自身はそのファイルの `MAST` 件数位置、
/// 他プラグインは `MAST` 一覧内の位置へ写す。参照先が対象ファイルの
/// マスター列に無い場合は変換できない (`None`)。
pub fn localize_id(order: &LoadOrder, plugin: usize, global: FormId) -> Option<FormId> {
    let info = order.plugins().get(plugin)?;
    let origin = order.origin_of(global)?;
    let low = global.0 & 0x00FF_FFFF;
    let top = if origin == plugin {
        info.masters.len()
    } else {
        let origin_name = &order.plugins()[origin].file_name;
        info.masters
            .iter()
            .position(|m| m.eq_ignore_ascii_case(origin_name))?
    };
    Some(FormId(((top as u32) << 24) | low))
}

/// 単一プラグインから読んだセル本体 (セル・配置・地形) の全 FormID
/// 参照を全体空間へ変換する。
///
/// 変換対象は後段の解決が全体空間で行われる参照すべて: セル自身と
/// その環境参照 (照明テンプレート・リージョン・気候・水・イメージ
/// スペース・音楽・音響)、配置の自身・ベース・テレポート先・連動親・
/// 所有者・スクリプト、地形の自身とテクスチャ参照 (BTXT / ATXT)。
/// プラグイン 0 (マスター無し) では恒等変換になるため、従来の
/// `Fallout3.esm` 単独読みの結果は変わらない。
pub fn globalize_cell_body(
    order: &LoadOrder,
    plugin: usize,
    cell: &mut CellRecord,
    refrs: &mut [RefrRecord],
    land: &mut Option<LandRecord>,
) {
    let g = |id: FormId| order.globalize(plugin, id).unwrap_or(id);
    cell.form_id = g(cell.form_id);
    cell.lighting_template = cell.lighting_template.map(g);
    for region in &mut cell.regions {
        *region = g(*region);
    }
    cell.climate = cell.climate.map(g);
    cell.water_type = cell.water_type.map(g);
    cell.image_space = cell.image_space.map(g);
    cell.music_type = cell.music_type.map(g);
    cell.acoustic_space = cell.acoustic_space.map(g);
    for refr in refrs.iter_mut() {
        refr.form_id = g(refr.form_id);
        refr.base_object = g(refr.base_object);
        if let Some(tp) = &mut refr.teleport {
            tp.dest_door = g(tp.dest_door);
        }
        if let Some(parent) = &mut refr.enable_parent {
            parent.parent = g(parent.parent);
        }
        refr.owner = refr.owner.map(g);
        refr.script = refr.script.map(g);
    }
    if let Some(land) = land.as_mut() {
        land.form_id = g(land.form_id);
        for tex in &mut land.base_textures {
            *tex = g(*tex);
        }
        for layer in &mut land.layers {
            layer.form_id = g(layer.form_id);
        }
    }
}

/// プラグインファイルを開く (セル本体読み込み用)。
pub fn open_plugin_reader(
    res: &PluginResolution,
    plugin: usize,
) -> Option<EsmReader<BufReader<File>>> {
    EsmReader::open(res.plugin_path(plugin)?).ok()
}
