//! 波B1-8c その2: 部位値・発射数・描画パス・Pipboy ボタン。

/// 0x0068d920: アクターなら部位表を引き、見つかればその actorValue。
/// 部位表なし／見つからない場合は id==14 で -1、それ以外は 26。
/// アクターでなければ常に 26。
pub fn body_part_value(has_actor: bool, is_actor: bool, parts: Option<&[(i32, i32)]>, id: i32) -> i32 {
    if has_actor && is_actor {
        if let Some(parts) = parts {
            if let Some(&(_, value)) = parts.iter().find(|&&(pid, _)| pid == id) {
                return value;
            }
        }
        return if id == 14 { -1 } else { 26 };
    }
    26
}

/// 発射数計算のデータ seam（0x0068d9f0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotsData {
    pub flags: u32,
    pub flag: bool,
    pub value: f32,
}

/// 0x0068d9f0: enabled かつ (データなし || flags&2) のとき
/// (value * scale) を u8 化し、0 でなければそれを返す。常時フォール
/// バックは 1。scale は alternate かつ data.flag のときだけ別定数。
/// データなしでゲートを通過する経路は原典では null 参照（未定義動作）
/// のため、value=0 として扱い結果 0 → 1 を返す形で記録する。
pub fn shots_count(data: Option<ShotsData>, enabled: i32, alternate: bool, scale_norm: f32, scale_alt: f32) -> u8 {
    if enabled != 0 && (data.is_none() || (data.unwrap().flags & 2) != 0) {
        let scale = if alternate && data.map(|d| d.flag).unwrap_or(false) {
            scale_alt
        } else {
            scale_norm
        };
        let value = data.map(|d| d.value).unwrap_or(0.0);
        let result = (value * scale) as u8;
        if result != 0 {
            return result;
        }
    }
    1
}

/// 0x0069b430: 描画パス。レンダーターゲット 0x2f を取得し、国境色は
/// 0、背景色はポート色で alpha を 1 に強制して設定、カリング描画後に
/// ターゲットを提示して解放する。手順を log seam へ記録する。
pub fn render_pass(log: &mut dyn FnMut(&'static str)) {
    log("get_target:47");
    log("border:0");
    log("bg_alpha:1");
    log("set_border");
    log("set_bg");
    log("cull_setup:7");
    log("accum");
    log("culler_flag:1");
    log("render_cam");
    log("render_accum");
    log("culler_done");
    log("accum_clear");
    log("flush");
    log("present");
    log("release_target");
}

/// Pipboy ボタンのノード存在 seam（0x00698b40）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PipboyNodes {
    pub button_node: bool,
    pub avail: [bool; 3],
    pub glow_node: bool,
    pub glows: [bool; 3],
    /// カリングを行う前提条件 (対象側の印)
    pub unk28_set: bool,
}

/// Pipboy ボタン状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PipboyState {
    pub availability: [bool; 3],
    pub glow_present: [bool; 3],
    pub glow_culled: [bool; 3],
}

/// 0x00698b40: ボタンノードがあれば3つの名前について可用性を再取得する。
/// グローノードがあればグロー3件を登録し ActivateButton(0) を呼ぶ:
/// 全グローがカリングされ、button>0 のときだけ [button-1] が外れる
/// （ここでは 0 なので全件カリングのまま）。
pub fn pipboy_buttons(nodes: &PipboyNodes, state: &mut PipboyState) {
    if nodes.button_node {
        state.availability = nodes.avail;
    }
    if nodes.glow_node {
        state.glow_present = nodes.glows;
        // 正典: 全グローのカリングは前提条件が真のときだけ
        if nodes.unk28_set {
            state.glow_culled = [true; 3];
        }
    }
}
