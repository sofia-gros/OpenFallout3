//! d06: 0x0046ad40, 0x00472310 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／引数）として差し込む。
use std::collections::HashSet;

// ---------- 共通の点 ----------

/// 3次元点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Pt {
    /// ベクトル長（原典ヘルパの定義どおり）。
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    /// 正規化（原典ヘルパどおり長さで割る）。
    pub fn normalized(self) -> Pt {
        let len = self.length();
        Pt { x: self.x / len, y: self.y / len, z: self.z / len }
    }
    /// 差。
    pub fn sub(self, other: Pt) -> Pt {
        Pt { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
    /// 和。
    pub fn add(self, other: Pt) -> Pt {
        Pt { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }
    /// スカラ倍。
    pub fn scale(self, s: f32) -> Pt {
        Pt { x: self.x * s, y: self.y * s, z: self.z * s }
    }
}

// ---------- 0x0046ad40: デカール振り分け ----------

/// 境界球。
#[derive(Clone, Copy, Debug, Default)]
pub struct Bound {
    /// 中心。
    pub center: Pt,
    /// 半径。
    pub radius: f32,
}

/// ジオメトリ情報。
#[derive(Clone, Copy, Debug)]
pub struct GeomInfo {
    /// オブジェクトトークン。
    pub id: usize,
    /// 描画除外フラグ。
    pub app_culled: bool,
    /// ワールド境界。
    pub world_bound: Bound,
}

/// オブジェクト情報。
#[derive(Clone, Copy, Debug)]
pub struct ObjInfo {
    /// オブジェクトトークン。
    pub id: usize,
    /// 描画除外フラグ。
    pub app_culled: bool,
    /// ジオメトリとしての側面。
    pub is_geometry: Option<GeomInfo>,
    /// ワールド境界。
    pub world_bound: Bound,
}

/// マテリアル情報。
#[derive(Clone, Copy, Debug)]
pub struct MaterialInfo {
    /// マテリアルトークン。
    pub id: usize,
    /// フラグ 0x24。
    pub flags24: u8,
}

/// デカール要求。
#[derive(Clone, Debug, Default)]
pub struct DecalRequest {
    /// 対象ジオメトリ。
    pub geom: Option<GeomInfo>,
    /// 参照トークン。
    pub ref_id: Option<usize>,
    /// 参照先オブジェクト（参照経路用）。
    pub ref_obj: Option<usize>,
    /// 位置。
    pub pos: Pt,
    /// 方向。
    pub dir: Pt,
    /// 強制フラグ（オフセット 0x77）。
    pub force77: bool,
    /// フラグ（オフセット 0x71）。
    pub flag71: u8,
    /// 高さ。
    pub height: f32,
    /// 幅。
    pub width: f32,
    /// マテリアル。
    pub material: Option<MaterialInfo>,
}

/// 全域値の束。
#[derive(Clone, Copy, Debug)]
pub struct DecalGlobals {
    /// 有効フラグ A。
    pub enabled_a: bool,
    /// 有効フラグ B。
    pub enabled_b: bool,
    /// 距離上限 A。
    pub dist_limit_a: f32,
    /// 距離上限 B。
    pub dist_limit_b: f32,
    /// 既定テクスチャトークン。
    pub default_tex: usize,
    /// 全域方向ベクトル。
    pub global_dir: Pt,
}

/// マネージャ状態。
#[derive(Clone, Debug, Default)]
pub struct DecalManager {
    /// フラグ（オフセット 0x04）。
    pub flag04: u8,
    /// ピッカー（遅延生成）。
    pub picker: Option<usize>,
    /// メモリタグの現在値。
    pub mem_tag: i32,
}

/// 0x0046ad40 が使う外部呼び出しの seam 群。
pub trait DecalSeams {
    /// カメラ位置。
    fn camera_pos(&mut self) -> Pt;
    /// 計測設定の有効判定。
    fn perf_enabled(&mut self) -> bool;
    /// デバッグ設定の有効判定。
    fn debug_enabled(&mut self) -> bool;
    /// 計測周波数。
    fn perf_frequency(&mut self) -> i64;
    /// 計測カウンタ。
    fn perf_counter(&mut self) -> i64;
    /// 計測結果の書式化出力。
    fn perf_report(&mut self, ticks: i64, micros: f64);
    /// ログ出力。
    fn log(&mut self, msg: &str);
    /// 上限到達ログ出力。
    fn log_max(&mut self, limit: u32);
    /// 通常デカールの追加。
    fn add_decal(&mut self, req: &DecalRequest);
    /// スキンデカールの追加。
    fn add_skin(&mut self, req: &DecalRequest);
    /// 現在のデカール数（全域）。
    fn decal_count(&mut self) -> u32;
    /// 上限値の取得。
    fn max_count(&mut self) -> u32;
    /// 参照の3Dオブジェクト取得。
    fn get_3d(&mut self, ref_id: usize) -> Option<ObjInfo>;
    /// ピッカー寸法の計算。
    fn pick_size(&mut self, height: f32, width: f32) -> usize;
    /// ピッカー生成。
    fn create_picker(&mut self, size: usize, arg: i32) -> usize;
    /// 描画状態の設定。
    fn render_state(&mut self, a: i32, b: i32, c: i32);
    /// ピッカーのテクスチャ設定。
    fn picker_set_texture(&mut self, picker: usize, tex: usize);
    /// マテリアルのテクスチャ取得。
    fn material_tex(&mut self, mat: usize) -> usize;
    /// ピッカーの衝突列挙。
    fn picker_pick(&mut self, picker: usize, from: &Pt, to: &Pt, radius: f32) -> i32;
    /// ピッカーの衝突オブジェクト取得。
    fn picker_hit_obj(&mut self, picker: usize, i: i32) -> Option<ObjInfo>;
    /// ピッカーの衝突位置・法線取得。
    fn picker_hit_data(&mut self, picker: usize, i: i32) -> (Pt, Pt);
    /// オブジェクトの所有者取得。
    fn get_owner(&mut self, obj: usize) -> Option<usize>;
    /// 所有者チェック。
    fn check_owner(&mut self, owner: usize, arg: i32) -> bool;
}

/// 上限判定つきのスキンデカール追加（種別2の共通部分）。
/// 上限取得 seam は原典の評価順どおり最大3回呼ばれる。
fn add_skin_gated(
    req: &mut DecalRequest,
    dist: f32,
    force: bool,
    globals: &DecalGlobals,
    seams: &mut dyn DecalSeams,
) {
    let count = seams.decal_count();
    if (dist <= globals.dist_limit_b && count < seams.max_count()) || force {
        seams.add_skin(req);
    } else if count >= seams.max_count() && seams.debug_enabled() {
        let limit = seams.max_count();
        seams.log_max(limit);
    }
}

/// 0x0046ad40: 種別（1/4/2）でデカール処理を振り分ける。メモリタグ 7 のスコープ。
/// 種別2の第3経路（ピッカー）ではマテリアル不在は原典ではヌル参照（未定義動作）のため、
/// ここではテクスチャ設定以降を打ち切る（記録のみ）。
pub fn add_decal_dispatch(
    mgr: &mut DecalManager,
    req: &mut DecalRequest,
    ai_type: i32,
    force: bool,
    globals: &DecalGlobals,
    seams: &mut dyn DecalSeams,
) {
    let saved_tag = mgr.mem_tag;
    mgr.mem_tag = 7;
    mgr.flag04 = 1;
    match ai_type {
        1 => {
            if globals.enabled_a {
                if let Some(geom) = req.geom {
                    if !geom.app_culled {
                        let camera = seams.camera_pos();
                        let delta = req.pos.sub(camera);
                        let distance = delta.length();
                        let mut freq_scale: f64 = 1000.0;
                        let mut start: i64 = 0;
                        if seams.perf_enabled() {
                            let freq = seams.perf_frequency();
                            freq_scale = freq as f64 * 1e-6;
                            start = seams.perf_counter();
                        }
                        if distance <= globals.dist_limit_a || req.force77 || force {
                            if seams.debug_enabled() {
                                seams.log("DECAL: Simple Decal Instantiated");
                            }
                            seams.add_decal(req);
                        }
                        if seams.perf_enabled() {
                            let end = seams.perf_counter();
                            let ticks = end - start;
                            seams.perf_report(ticks, ticks as f64 / freq_scale);
                        }
                    }
                }
            }
        }
        4 => {
            if globals.enabled_a {
                if let Some(geom) = req.geom {
                    if !geom.app_culled {
                        req.flag71 = 1;
                        seams.add_decal(req);
                    }
                }
            }
        }
        2 => {
            let primary = globals.enabled_b && req.geom.is_some() && !req.geom.unwrap().app_culled;
            if primary {
                let geom = req.geom.unwrap();
                let camera = seams.camera_pos();
                let bound = geom.world_bound;
                let dist = bound.center.sub(camera).length() - bound.radius;
                add_skin_gated(req, dist, force, globals, seams);
            } else if globals.enabled_b && req.ref_obj.is_some() {
                let ref_id = req.ref_obj.unwrap();
                let camera = seams.camera_pos();
                if let Some(obj3d) = seams.get_3d(ref_id) {
                    let bound = obj3d.world_bound;
                    let dist = bound.center.sub(camera).length() - bound.radius;
                    let obj3d2 = seams.get_3d(ref_id);
                    if let Some(obj3d2) = obj3d2 {
                        if let Some(geom) = obj3d2.is_geometry {
                            if !obj3d2.app_culled {
                                req.geom = Some(geom);
                                add_skin_gated(req, dist, force, globals, seams);
                            }
                        }
                    }
                }
            } else if globals.enabled_a {
                req.dir = req.dir.normalized();
                if mgr.picker.is_none() {
                    let size = seams.pick_size(req.height, req.width);
                    mgr.picker = Some(seams.create_picker(size, 1));
                }
                let picker = mgr.picker.unwrap();
                seams.render_state(0x27, 8, 0);
                seams.render_state(0x27, 0x1d, 0);
                if let Some(mat) = req.material {
                    let tex = if mat.flags24 & 1 != 0 {
                        seams.material_tex(mat.id)
                    } else {
                        globals.default_tex
                    };
                    seams.picker_set_texture(picker, tex);
                    let end = req.pos.add(req.dir.scale(80.0));
                    let mut count = seams.picker_pick(picker, &req.pos, &end, 32.0);
                    if count == 0 {
                        let new_dir = req.dir.add(globals.global_dir.scale(-1.0).scale(2.0)).normalized();
                        req.dir = new_dir;
                        let end2 = req.pos.add(new_dir.scale(80.0));
                        count = seams.picker_pick(picker, &req.pos, &end2, 32.0);
                    }
                    let mut hits: HashSet<usize> = HashSet::new();
                    for i in 0..count {
                        if let Some(obj) = seams.picker_hit_obj(picker, i) {
                            let (pos, normal) = seams.picker_hit_data(picker, i);
                            let normal = normal.normalized();
                            let owner = seams.get_owner(obj.id);
                            if obj.app_culled || owner.is_none() || !seams.check_owner(owner.unwrap(), 1) {
                                continue;
                            }
                            if !hits.contains(&obj.id) {
                                req.pos = pos;
                                req.dir = normal;
                                req.geom = Some(GeomInfo { id: obj.id, app_culled: obj.app_culled, world_bound: obj.world_bound });
                                seams.add_decal(req);
                                hits.insert(obj.id);
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    mgr.mem_tag = saved_tag;
}

