//! 水面設定キーワードディスパッチの下書き（部分着地）。
//!
//! キーワードと値の抽出、タイマ計測、水生成の呼び出しは名前つきシームで表す。
//! 中核の分岐順序・範囲検証・代入先（ノード側／大域側）の切替はトレースどおり。
//! トレース上で本体が空のキーワード（velocity / direction / amplitude /
//! frequency / blend）は空分岐として残す。

/// 水面ノード側の調整可能フィールド。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WaterNodeSettings {
    /// 反射量。
    pub reflect_amt: f32,
    /// 歪み量。
    pub distort: f32,
    /// フレネル項。
    pub fresnel: f32,
    /// 不透明度（0.0〜1.0）。
    pub opacity: f32,
    /// ノイズ尺度。
    pub noise: f32,
    /// 霧量（0.0〜1.0）。
    pub fog: f32,
    /// 無効化フラグ。
    pub disabled: bool,
    /// 反射トグル。
    pub reflect: bool,
    /// 屈折トグル。
    pub refract: bool,
    /// 深度トグル。
    pub depth: bool,
}

/// 大域側の水面設定。ノードが無い場合の代入先。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WaterGlobalSettings {
    /// 反射量。
    pub reflect_amt: f32,
    /// 歪み量。
    pub distort: f32,
    /// フレネル項。
    pub fresnel: f32,
    /// 不透明度（0.0〜1.0）。
    pub opacity: f32,
    /// ノイズ尺度。
    pub noise: f32,
    /// 霧量（0.0〜1.0）。
    pub fog: f32,
    /// 変位力。
    pub displace_force: f32,
    /// 変位速度。
    pub displace_velocity: f32,
    /// 変位減衰距離。
    pub displace_falloff: f32,
    /// 変位減衰係数。
    pub displace_dampener: f32,
    /// 雨の力。
    pub rain_force: f32,
    /// 雨の速度。
    pub rain_velocity: f32,
    /// 雨の減衰距離。
    pub rain_falloff: f32,
    /// 雨粒の大きさ。
    pub rain_size: f32,
    /// 大域設定が変更されたことを示すバイト（0/1）。
    pub dirty: u8,
    /// 大域反射設定。
    pub reflect_setting: bool,
    /// 大域屈折設定。
    pub refract_setting: bool,
    /// 大域深度設定。
    pub depth_setting: bool,
}

/// 自動水生成の計測・生成シーム。
pub struct AutoWaterSeams<'a> {
    /// 性能カウンタ周波数の取得。
    pub perf_frequency: &'a mut dyn FnMut() -> i64,
    /// 性能カウンタの取得（開始・終了の2回呼ばれる）。
    pub perf_counter: &'a mut dyn FnMut() -> i64,
    /// 配置可能水の生成（セル名を返す）。
    pub generate_placeable: &'a mut dyn FnMut() -> String,
    /// 水がロックされているか。
    pub is_water_locked: &'a mut dyn FnMut() -> bool,
    /// 水マネージャ側の再生成。
    pub regenerate: &'a mut dyn FnMut(),
    /// LOD 切替シーム（引数は (真, 1, 1) 相当の呼び出し記録用）。
    pub toggle_lod: &'a mut dyn FnMut(),
    /// 水マネージャが存在するか（LOD 分岐の条件）。
    pub has_water_manager: bool,
}

fn in_range(value: f32, lo: f32, hi: f32) -> bool {
    value >= lo && value <= hi
}

/// 水面設定のキーワードディスパッチ本体。
/// 抽出失敗時はキーワード一覧をメッセージに出して偽を返す。
/// 対象参照がある場合のみノード取得シームが呼ばれ、ノードがあれば
/// ノード側へ、無ければ大域側へ代入する分岐をキーワードごとに再現する。
#[allow(clippy::too_many_arguments)]
pub fn modify_water_setting(
    extract: impl FnOnce(&mut String, &mut f32) -> bool,
    this_present: bool,
    fetch_node: impl FnOnce() -> Option<WaterNodeSettings>,
    node_out: &mut Option<WaterNodeSettings>,
    globals: &mut WaterGlobalSettings,
    seams: &mut AutoWaterSeams,
    message: impl FnMut(&str),
) -> bool {
    let mut message = message;
    let mut keyword = String::new();
    let mut value: f32 = 0.0;
    if !extract(&mut keyword, &mut value) {
        message("reflectamt, fresnel, opacity, speed, noise, reflect, refract, lod");
        return false;
    }
    let mut node: Option<WaterNodeSettings> = None;
    if this_present {
        node = fetch_node();
    }
    let key = keyword.as_str();
    let eq = |s: &str| key.eq_ignore_ascii_case(s);
    if eq("velocity") {
        // トレース上は空分岐。
    } else if eq("direction") {
        // 範囲検証のみで本体は空（トレースどおり）。
        let _ = in_range(value, 0.0, 360.0);
    } else if eq("amplitude") {
        // トレース上は空分岐。
    } else if eq("frequency") {
        // トレース上は空分岐。
    } else if eq("reflectamt") {
        if in_range(value, 0.0, 1.0) {
            if let Some(n) = node.as_mut() {
                n.reflect_amt = value;
                message(&format!("set water reflectivity amount to {}", value as f64));
                n.disabled = false;
            } else {
                globals.reflect_amt = value;
                message(&format!("set water reflectivity amount to {}", value as f64));
                globals.dirty = 1;
            }
        } else {
            message("usage : mws reflectamt (0.0 - 1.0)");
        }
    } else if eq("distort") {
        if let Some(n) = node.as_mut() {
            n.distort = value;
            message(&format!("set water distortion amount to {}", value as f64));
            n.disabled = false;
        } else {
            globals.distort = value;
            message(&format!("set water distortion amount to {}", value as f64));
            globals.dirty = 1;
        }
    } else if eq("fresnel") {
        if in_range(value, 0.0, 1.0) {
            if let Some(n) = node.as_mut() {
                n.fresnel = value;
                message(&format!("set fresnel term to {}", value as f64));
                n.disabled = false;
            } else {
                globals.fresnel = value;
                message(&format!("set fresnel term to {}", value as f64));
                globals.dirty = 1;
            }
        } else {
            message("usage : mws fresnel (0.0 - 1.0)");
        }
    } else if eq("opacity") {
        if in_range(value, 0.0, 100.0) {
            if let Some(n) = node.as_mut() {
                n.opacity = value / 100.0;
                message(&format!("set water opacity to {}", value as i32));
                n.disabled = false;
            } else {
                globals.opacity = value / 100.0;
                message(&format!("set water opacity to {}", value as i32));
                globals.dirty = 1;
            }
        } else {
            message("usage : mws opacity (0.0 - 100.0)");
        }
    } else if eq("blend") {
        // トレース上は空分岐。
    } else if eq("noise") {
        if in_range(value, 0.0, 100.0) {
            if let Some(n) = node.as_mut() {
                n.noise = value;
                message(&format!("set noise scale to {}", value as f64));
                n.disabled = false;
            } else {
                globals.noise = value;
                message(&format!("set noise to {}", value as f64));
                globals.dirty = 1;
            }
        } else {
            message("usage : mws noise (0.0 - 100.0)");
        }
    } else if eq("off") {
        if let Some(n) = node.as_mut() {
            n.disabled = true;
        } else {
            globals.dirty = 0;
        }
    } else if eq("displaceforce") {
        if in_range(value, 0.0, 1.0) {
            globals.displace_force = value;
            globals.dirty = 1;
        }
    } else if eq("displacevelocity") {
        if in_range(value, 0.0, 1.0) {
            globals.displace_velocity = value;
            globals.dirty = 1;
        }
    } else if eq("displacefalloff") {
        if in_range(value, 0.0, 1.0) {
            globals.displace_falloff = value;
            globals.dirty = 1;
        }
    } else if eq("displacedampener") {
        if in_range(value, 0.0, 20.0) {
            globals.displace_dampener = value;
            globals.dirty = 1;
        }
    } else if eq("rainforce") {
        if in_range(value, 0.0, 1.0) {
            globals.rain_force = value;
            globals.dirty = 1;
        }
    } else if eq("rainvelocity") {
        if in_range(value, 0.0, 1.0) {
            globals.rain_velocity = value;
            globals.dirty = 1;
        }
    } else if eq("rainfalloff") {
        if in_range(value, 0.0, 1.0) {
            globals.rain_falloff = value;
            globals.dirty = 1;
        }
    } else if eq("rainsize") {
        if in_range(value, 0.0, 1.0) {
            globals.rain_size = value;
            globals.dirty = 1;
        }
    } else if eq("reflect") {
        if let Some(n) = node.as_mut() {
            if n.reflect {
                n.reflect = false;
                message("Toggle Reflections : OFF");
            } else {
                n.reflect = true;
                message("Toggle Reflections : ON");
            }
        } else if globals.reflect_setting {
            globals.reflect_setting = false;
            message("Toggle Global Water Reflections : OFF");
        } else {
            globals.reflect_setting = true;
            message("Toggle Global Water Reflections : ON");
        }
    } else if eq("refract") {
        if let Some(n) = node.as_mut() {
            if n.refract {
                n.refract = false;
                message("Toggle Refractions : OFF");
            } else {
                // トレースではこの分岐の代入先が反射フラグ側になっている。
                n.reflect = true;
                message("Toggle Refractions : ON");
            }
        } else if globals.refract_setting {
            globals.refract_setting = false;
            message("Toggle Global Water Refractions : OFF");
        } else {
            globals.refract_setting = true;
            message("Toggle Global Water Refractions : ON");
        }
    } else if eq("depth") {
        if let Some(n) = node.as_mut() {
            if n.depth {
                n.depth = false;
                message("Toggle Depth : OFF");
            } else {
                n.depth = true;
                message("Toggle Depth : ON");
            }
        } else if globals.depth_setting {
            globals.depth_setting = false;
            message("Toggle Global Water Depth : OFF");
        } else {
            globals.depth_setting = true;
            message("Toggle Global Water Depth : ON");
        }
    } else if eq("fog") {
        if in_range(value, 0.0, 100.0) {
            if let Some(n) = node.as_mut() {
                n.fog = value / 100.0;
                message(&format!("set fog amount to {}", value as i32));
                n.disabled = false;
            } else {
                globals.fog = value / 100.0;
                message(&format!("set fog amount to {}", value as i32));
                globals.dirty = 1;
            }
        }
    } else if eq("lod") {
        if seams.has_water_manager {
            (seams.toggle_lod)();
            message("Toggle LOD Water");
        }
    } else if eq("autowater") {
        // 初期値 1000.0 は周波数取得直後に上書きされる（トレースどおり）。
        let start_freq = (seams.perf_frequency)();
        let seconds_per_tick: f64 = start_freq as f64 * 0.000001;
        let freq = (seams.perf_counter)();
        let cell_name = (seams.generate_placeable)();
        let end = (seams.perf_counter)();
        let dt = end - freq;
        message(&format!(
            "GeneratePlaceableWaterForCell() for cell {}: Ticks: {}, Microseconds: {}",
            cell_name,
            dt,
            dt as f64 / seconds_per_tick
        ));
        if !(seams.is_water_locked)() {
            (seams.regenerate)();
        }
    }
    *node_out = node;
    true
}
