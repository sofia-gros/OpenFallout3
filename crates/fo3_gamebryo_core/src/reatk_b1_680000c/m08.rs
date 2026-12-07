//! 波B1-8c その8: 痛みメニュー・レイ選択・骨の傷ブレンド。

/// 線形補間（原典 LinearInterpolate68 と同じ式）。
pub fn lerp68(a: f32, b: f32, lo: f32, hi: f32, v: f32) -> f32 {
    a + (b - a) * ((v - lo) / (hi - lo))
}

/// 痛みメニューの状態（0x0068c4e0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PainState {
    pub pain: f32,
    pub last: u32,
    pub last_hurt: u32,
    pub value_id: i32,
    pub current37: f32,
    pub speed: f32,
}

/// 0x0068c4e0: 傷の相互作用を更新し、痛みを dt/1000*30 で増やして
/// 100 で頭打ちにする。乱数 seam の結果が 1 のときだけ、60/85/100 の
/// 閾値跨ぎで対応する痛み音を鳴らす。last を更新し、部位割合との差分で
/// アクター値を修正し、痛みで補間した間隔を超えたら Hurt を呼ぶ。
/// 最後に現在値(37)を "%i%%" で書式化してタイルへ設定する。
pub fn pain_update(s: &mut PainState, now: u32, rng_total: u32, limb_pct: i32, log: &mut dyn FnMut(&'static str)) {
    log("wound_update");
    let _ = s.speed;
    let z = s.pain;
    // 増分は倍精度チェーン (差分は符号なし→倍精度の正確変換、除算・乗算も
    // 倍精度) で計算し、格納点でのみ単精度へ丸める
    let diff = now.wrapping_sub(s.last);
    s.pain = ((s.pain as f64) + ((diff as f64) / 1000.0) * 30.0) as f32;
    if s.pain > 100.0 {
        s.pain = 100.0;
    }
    if rng_total == 1 {
        if z < 60.0 && s.pain > 60.0 {
            log("sound:UISurgeryPain01");
        } else if z < 85.0 && s.pain > 85.0 {
            log("sound:UISurgeryPain02");
        } else if z < 100.0 && s.pain == 100.0 {
            log("sound:UISurgeryPain03");
        }
    }
    s.last = now;
    log("mod_actor_value");
    let interval = lerp68(lerp68(100.0, 500.0, 0.0, 100.0, s.current37), 1000.0, 100.0, 0.0, s.pain);
    if now.wrapping_sub(s.last_hurt) as f32 > interval {
        log("hurt");
        s.last_hurt = now;
    }
    let _ = limb_pct;
    log("format_value");
}

/// 0x00694950 のクエリフィルタ合成: (filter & 0xffff0027) | 0x27。
pub fn pick_filter(filter: u32) -> u32 {
    (filter & 0xffff_0027) | 0x27
}

/// 0x00694950: レイのヒットを順に走査し、参照と基礎が両方非ゼロで、
/// 対象リストにキーが一致するものがあれば: 現在の対象なら false、
/// そうでなければメニュー状態を消して対象を切り替え true。
/// 全て外れたら false。flag106 の早期 false は呼び出し側の状態として
/// ここでは menu_present 引数に含めない（本体冒頭の分岐は log で記録）。
pub fn ray_pick(hits: &[(u32, u32)], targets: &[u32], current: u32, menu_present: bool) -> bool {
    for &(r, base) in hits {
        if r != 0 && base != 0 {
            for &key in targets {
                if key == base {
                    if key == current {
                        return false;
                    }
                    let _ = menu_present;
                    return true;
                }
            }
        }
    }
    false
}

/// 0x0068afb0 のブレンド係数: bracket 1〜4 で式が切り替わる。
/// c1/c2 は未同定の大域定数 seam。bracket 0 では 0 のまま。
pub fn bone_blend(bracket: i32, value: f32, c1: f64, c2: f64) -> f32 {
    let v = value as f64;
    let r = match bracket {
        1 => (c1 - (v - c2)) / c1,
        2 => ((c1 - (v - 50.0)) + c1) / 50.0,
        3 => ((c1 - (v - c1)) + 50.0) / c2,
        4 => ((c1 - v) + c2) / 100.0,
        _ => 0.0,
    };
    r as f32
}

/// 傷エントリ seam（0x0068afb0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneEntry {
    pub owner_matches: bool,
    pub weight: f32,
    pub radius: f32,
}

/// 0x0068afb0: ホストが無ければ戻る。管理者があれば傷を引く（無ければ
/// 新規作成して一覧へ追加）し、各シーケンスについて名前が一致しない
/// ブロックを除去し、一致したものをエントリへ集める。bracket から
/// ブレンド係数を求め、傷があり bracket が非ゼロなら各エントリを
/// 有効化し、キャッシュ済みかつ非 dirty なら radius を、そうでなければ
/// weight*blend を適用する。最後に dirty を落としてホストを更新する。
pub fn bone_wound_update(
    has_host: bool,
    has_manager: bool,
    entries: &mut [BoneEntry],
    bracket: i32,
    value: f32,
    c1: f64,
    c2: f64,
    cached: bool,
    dirty: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if !has_host {
        return;
    }
    let blend = bone_blend(bracket, value, c1, c2);
    // 正典: 収集・適用ループ・ホスト更新の全てが管理者の内側
    if has_manager {
        log("collect_sequences");
    if bracket != 0 {
        for e in entries.iter_mut() {
            if e.owner_matches {
                log("activate");
            }
            log("set_weight0");
            if !cached || dirty {
                let w = e.weight * blend;
                e.radius = w;
                log("apply_blend");
            } else {
                log("apply_radius");
            }
        }
    }
    log("host_update");
    }
}

/// レイ生成とヒット副作用を含むピック全体の状態 (0x00694950 本体)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RayPickState {
    /// 早期リターンの条件 (真なら即 false)
    pub blocked_early: bool,
    /// メニューが存在するか
    pub menu_present: bool,
    /// メニュー側の印 (ヒット時に 0 へ戻す)
    pub menu_flag_f0: i32,
    /// 現在の対象キー
    pub current: u32,
    /// セルの印 (bit0 でワールド選択が変わる)
    pub cell_flags: u32,
    /// 画面座標 (レイ生成の seam 入力)
    pub screen: (f32, f32),
    /// レイ原点スケール後の値 (seam で確定する最終原点)
    pub ray_origin: [f32; 3],
    /// 方向へ係数を適用した後の値 (seam で確定する最終方向)
    pub ray_dir: [f32; 3],
}

/// 0x00694950 本体: 早期条件で false。画面座標からレイを生成し、
/// 選択用マスクを設定し、原点をスケールし、方向へ係数を適用し、
/// セルの印でワールドを選び、レイを飛ばす。ヒット時はメニューの印を
/// 戻し、可視性更新を呼び、現在対象をヒットのキーへ切り替える。
/// ray_hits はレイキャスト結果の seam (キー, 基礎キー) 列。
pub fn ray_pick_full(
    s: &mut RayPickState,
    ray_hits: &[(u32, u32)],
    targets: &[u32],
    log: &mut dyn FnMut(&'static str),
) -> bool {
    if s.blocked_early {
        return false;
    }
    log("screen_to_ray");
    log("set_target_mask");
    log("scale_origin");
    log("apply_dir_factor");
    if s.cell_flags & 1 != 0 {
        log("select_world_cell");
    } else {
        log("select_world_default");
    }
    log("cast_ray");
    let filter = pick_filter(0);
    let _ = filter;
    if ray_pick(ray_hits, targets, s.current, s.menu_present) {
        // ヒットしたキーは ray_pick の走査条件を満たした最初の組
        let hit_key = ray_hits
            .iter()
            .find(|&&(key, base)| key != 0 && base != 0 && targets.contains(&base) && base != s.current)
            .map(|&(_, base)| base);
        if s.menu_present {
            s.menu_flag_f0 = 0;
            log("menu_flag_clear");
        }
        log("call_visibility_update");
        if let Some(key) = hit_key {
            s.current = key;
        }
        return true;
    }
    false
}
