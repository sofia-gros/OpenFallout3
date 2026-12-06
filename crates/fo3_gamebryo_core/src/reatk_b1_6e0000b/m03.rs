//! その3: 終了処理・プロセス一括処理・描画更新。
//! 副作用はイベント列で表す。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    EndNow,
    V116Call,
    SetTimeScale(u8),
    GuardInc,
    GuardDec,
    V190Call(i32),
    NodeCheck([i32; 3]),
    LoaderTouch([i32; 3]),
    LoaderPair,
    BusySet(u8),
    ProcessHit(u32),
    GlobalProcessHit,
    RenderPass(u8),
}

/// 0x006e46e0: 終了済みなら即帰る。条件が成立すれば分岐処理、しなければ終了処理 seam。
/// 戻り値: 最終的に busy が立ったか等ではなく、イベント列が本体。
#[allow(clippy::too_many_arguments)]
pub fn end_update(
    ended: bool,
    flag_f3: bool,
    alt_check: &mut dyn FnMut() -> bool,
    unk06: bool,
    unk07: u8,
    v116: &mut dyn FnMut() -> i32,
    time_scale_bits: u32,
    scale_value_bits: u32,
    node: Option<(u32, bool, bool, Option<i32>)>, // node id, flag1, inside, handle
    resource: Option<(u8, i32, i32)>,            // type, y, z 相当
    loader_ok: bool,
    has_wad: bool,
    events: &mut Vec<Ev>,
) {
    if ended {
        return;
    }
    if flag_f3 == ended || alt_check() {
        if unk06 {
            if v116() == 0 {
                return;
            }
            events.push(Ev::V116Call);
            events.push(Ev::SetTimeScale(unk07));
            let _ = time_scale_bits;
            return;
        } else if v116() != 0 {
            events.push(Ev::V116Call);
            events.push(Ev::GuardInc);
            events.push(Ev::V190Call(scale_value_bits as i32));
            events.push(Ev::GuardDec);
        }
        let (node_id, flag1, inside, handle) = match node {
            None => return,
            Some(n) => n,
        };
        if flag1 {
            return;
        }
        events.push(Ev::NodeCheck([node_id as i32, 0, 0]));
        if inside {
            return;
        }
        let handle = handle.unwrap_or(0);
        let _ = handle;
        let (rtype, y, z) = match resource {
            None => return,
            Some(r) => r,
        };
        if rtype != 3 && rtype != 6 {
            events.push(Ev::LoaderTouch([y, z, 0]));
            if loader_ok {
                events.push(Ev::LoaderPair);
            }
        }
        events.push(Ev::BusySet(1));
        events.push(Ev::ProcessHit(node_id));
        events.push(Ev::BusySet(0));
        if has_wad {
            events.push(Ev::GlobalProcessHit);
        }
    } else {
        events.push(Ev::EndNow);
    }
}

/// 0x006e57b0: トグルフラグの反転を伴うプロセス一括処理。戻り値は処理後のフラグ値。
pub fn process_toggle(
    flag_a: bool,
    flag_b: bool,
    actors: &[(u32, bool, bool, bool)], // id, present, dead-check, has-vfn
    player_process: u32,
    events: &mut Vec<Ev>,
) -> bool {
    if flag_a {
        if flag_b {
            for &(id, present, dead, vfn) in actors {
                if present && !dead && vfn {
                    events.push(Ev::ProcessHit(id));
                }
            }
            events.push(Ev::ProcessHit(player_process));
        }
        false
    } else {
        true
    }
}

/// 0x006e6190: 描画更新。ターゲット経路かどうかで前後処理が変わり、可視フラグを落として
/// 2パス描画し、参照の付け替え（減算→代入→加算）と後始末を行う。イベント列で順序を固定する。
pub fn render_update(
    target_path: bool,
    visible: bool,
    camera_ref: u32,
    self_ref: u32,
    counter: u32,
    events: &mut Vec<Ev>,
) -> u32 {
    if target_path {
        events.push(Ev::RenderPass(0x26));
        events.push(Ev::RenderPass(1)); // viewport 保存→固定 viewport→対象描画
    } else {
        events.push(Ev::RenderPass(2)); // mode 0 有効化
    }
    events.push(Ev::RenderPass(3)); // 可視フラグを落として第一パス
    if camera_ref != self_ref {
        events.push(Ev::RenderPass(4)); // 旧参照の減算
        events.push(Ev::RenderPass(5)); // 新参照の加算（self_ref が 0 でない場合のみ原典は加算）
    }
    events.push(Ev::RenderPass(6)); // 本体描画2コール
    events.push(Ev::RenderPass(7)); // カメラ参照の減算とクリア
    events.push(Ev::RenderPass(8)); // 第二パス（通常角度）
    let mut counter = counter;
    if target_path {
        events.push(Ev::RenderPass(9)); // viewport 復元
    } else {
        counter = counter.wrapping_sub(1);
        events.push(Ev::RenderPass(10)); // mode 7 無効化
    }
    let _ = visible;
    counter
}
