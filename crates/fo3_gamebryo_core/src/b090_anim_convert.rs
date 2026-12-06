//! 旧形式コントローラ変換とシーケンス走査変換の下書き。
//!
//! 変換本体は外部オブジェクトへの呼出が多いため、各呼出を名前つき
//! シーム（記録用ログ）として明示し、制御フロー（走査順序、短絡、
//! 参照カウントの増減順序、最後の後処理）は中核計算として実装する。

/// 型判定シーム：対象が指定の型かどうかを返す。
pub type KindCheck = fn(u32, u32) -> bool;

/// 走査対象コントローラ。
#[derive(Clone, Debug)]
pub struct StubController {
    /// コントローラ識別子（型判定に使う）。
    pub id: u32,
    /// 次コントローラのインデックス。
    pub next: Option<usize>,
    /// トラックの型識別子。
    pub track_kind: u32,
    /// 設定コピー済みかどうか。
    pub settings_copied: bool,
    /// 終了処理済みかどうか。
    pub finished: bool,
    /// リセット済みかどうか。
    pub track_reset: bool,
}

/// シーケンス側の状態。
pub struct SequenceView {
    /// 管理側コントローラ列。
    pub controllers: Vec<StubController>,
    /// シーケンスのデータ識別子。
    pub data: u32,
}

/// トラック種別を表す定数（判定シームへ渡す期待値）。
pub const TRACK_KIND: u32 = 1;
/// コントローラ種別を表す定数。
pub const CONTROLLER_KIND: u32 = 2;

/// シーケンス走査変換：管理列を先頭から辿り、対象型コントローラの
/// トラックが対象型なら、補間データを設定し、設定コピー、時間範囲の
/// 取得と再設定、終了、リセットを行って走査を打ち切る。最後に管理側の
/// 後処理シームを呼ぶ。
pub fn convert_sequence_controllers(
    seq: &mut SequenceView,
    is_kind: KindCheck,
    seam_log: &mut Vec<&'static str>,
) {
    let mut idx = Some(0usize);
    if seq.controllers.is_empty() {
        idx = None;
    }
    while let Some(i) = idx {
        if is_kind(seq.controllers[i].id, CONTROLLER_KIND) {
            if is_kind(seq.controllers[i].track_kind, TRACK_KIND) {
                seam_log.push("set_interp_data");
                seq.controllers[i].settings_copied = true;
                seam_log.push("copy_settings");
                seam_log.push("get_time_range");
                seam_log.push("set_time_range");
                seq.controllers[i].finished = true;
                seam_log.push("finish");
                seq.controllers[i].track_reset = true;
                seam_log.push("reset_track");
                break;
            }
        }
        idx = seq.controllers[i].next;
    }
    seam_log.push("manager_post_process");
}

/// 旧形式コントローラ変換の制御フロー結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConvertOutcome {
    /// 既存コントローラへ補間を設定した。
    AttachedToExisting,
    /// 新規コントローラを作って差し替えた。
    CreatedFresh,
}

/// 旧形式コントローラの変換：ホストから対象コントローラを探して加算し、
/// 補間オブジェクトを (第1データ, 第2データ) の順で生成し、フラグ群と
/// 時刻フィールドを旧側から写す。対象の補間スロットが空なら既存へ設定し、
/// そうでなければ新規を作って差し替え、次ポインタの付け替えと加算を行う。
/// 最後に補間の更新、ホスト後処理、対象の減算を行う。呼出順序をログに残す。
#[allow(clippy::too_many_arguments)]
pub fn convert_legacy_controller(
    controller_found: bool,
    existing_has_interp: bool,
    flags: [bool; 6],
    times: (f32, f32, u32),
    log: &mut Vec<&'static str>,
) -> (ConvertOutcome, [bool; 6], (f32, f32, u32)) {
    if controller_found {
        log.push("inc_controller");
    }
    log.push("alloc_interp");
    log.push("init_interp_path_then_percent");
    log.push("set_flag2");
    log.push("set_flag3");
    log.push("copy_data");
    log.push("set_flag4");
    log.push("set_flag5");
    log.push("copy_times");
    log.push("set_flag6");
    log.push("set_flag1");
    let outcome = if controller_found && !existing_has_interp {
        log.push("set_interp_existing");
        log.push("copy_settings");
        ConvertOutcome::AttachedToExisting
    } else {
        log.push("alloc_fresh");
        log.push("dec_old_controller");
        log.push("inc_fresh_controller");
        log.push("set_interp_fresh");
        log.push("set_target");
        log.push("copy_settings");
        log.push("splice_next");
        log.push("swap_next_pointer");
        log.push("inc_controller_for_next");
        ConvertOutcome::CreatedFresh
    };
    log.push("update_interp");
    log.push("host_post_process");
    log.push("dec_controller");
    (outcome, flags, times)
}

/// 子リスト再帰変換：対象が空なら戻り、対象型でなければ戻る。
/// コントローラ列を次ポインタを先に控えて辿り、種別 A なら変換 1、
/// 種別 B なら補間生成、種別 C なら旧形式変換を呼ぶ（記録）。
/// その後シーンノードなら子を順に再帰する。
pub struct AvObject {
    /// 型識別子。
    pub kind: u32,
    /// シーンノードかどうか。
    pub is_scene_node: bool,
    /// コントローラ列 (種別, 次があるか)。
    pub controllers: Vec<u32>,
    /// 子オブジェクト。
    pub children: Vec<AvObject>,
}

/// 型定数：対象ノード種別。
pub const NODE_KIND: u32 = 100;
/// コントローラ種別 A。
pub const CTRL_A: u32 = 201;
/// コントローラ種別 B。
pub const CTRL_B: u32 = 202;
/// コントローラ種別 C。
pub const CTRL_C: u32 = 203;

/// 再帰変換を実行し、呼出記録を返す。
pub fn convert_av_object(obj: &AvObject, log: &mut Vec<String>) {
    if obj.kind != NODE_KIND {
        return;
    }
    for (i, ctrl) in obj.controllers.iter().enumerate() {
        // 次ポインタは処理前に控える（走査順序の保持）。
        let _next_index = i + 1;
        if *ctrl == CTRL_A {
            log.push("convert_seq".to_string());
        } else if *ctrl == CTRL_B {
            log.push("create_interp".to_string());
        } else if *ctrl == CTRL_C {
            log.push("convert_legacy".to_string());
        }
    }
    if obj.is_scene_node {
        for child in &obj.children {
            convert_av_object(child, log);
        }
    }
}

/// バージョンゲート付き変換入口：バージョンが上限以上なら戻り、
/// 対象が空なら戻り、仮想呼出で得たノード列を辿って番兵ノードに
/// 一致したら再帰変換を呼んで打ち切る。
pub fn gated_convert(
    version: u32,
    target_present: bool,
    node_chain: &[u32],
    sentinel: u32,
    obj: &AvObject,
    log: &mut Vec<String>,
) {
    if version >= 0x0a01_0068 {
        return;
    }
    if !target_present {
        return;
    }
    for node in node_chain {
        if *node == sentinel {
            convert_av_object(obj, log);
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(id: u32, expect: u32) -> bool {
        id == expect
    }

    #[test]
    fn sequence_scan_breaks_on_match() {
        let mut seq = SequenceView {
            controllers: vec![
                StubController { id: 9, next: Some(1), track_kind: 9, settings_copied: false, finished: false, track_reset: false },
                StubController { id: CONTROLLER_KIND, next: None, track_kind: TRACK_KIND, settings_copied: false, finished: false, track_reset: false },
            ],
            data: 7,
        };
        let mut log = Vec::new();
        convert_sequence_controllers(&mut seq, kind, &mut log);
        assert!(seq.controllers[1].finished);
        assert_eq!(log.last(), Some(&"manager_post_process"));
    }

    #[test]
    fn legacy_paths() {
        let mut log = Vec::new();
        let (out, _, _) = convert_legacy_controller(true, false, [false; 6], (0.0, 1.0, 0), &mut log);
        assert_eq!(out, ConvertOutcome::AttachedToExisting);
        let mut log2 = Vec::new();
        let (out2, _, _) = convert_legacy_controller(true, true, [true; 6], (0.0, 1.0, 0), &mut log2);
        assert_eq!(out2, ConvertOutcome::CreatedFresh);
        assert_eq!(log2.last(), Some(&"dec_controller"));
    }

    #[test]
    fn av_recursion_and_gate() {
        let obj = AvObject {
            kind: NODE_KIND,
            is_scene_node: true,
            controllers: vec![CTRL_A, CTRL_C],
            children: vec![AvObject { kind: NODE_KIND, is_scene_node: false, controllers: vec![CTRL_B], children: vec![] }],
        };
        let mut log = Vec::new();
        convert_av_object(&obj, &mut log);
        assert_eq!(log, vec!["convert_seq", "convert_legacy", "create_interp"]);
        let mut log2 = Vec::new();
        gated_convert(0x0a01_0068, true, &[1], 1, &obj, &mut log2);
        assert!(log2.is_empty());
        gated_convert(0x0a01_0000, true, &[5, 1], 1, &obj, &mut log2);
        assert_eq!(log2.len(), 3);
    }
}
