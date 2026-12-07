//! 第一群その6: キュー排出・投影判定・単一生成・アニメ更新等の本体群。

/// キューのノード（arena 上の索引で鎖を表す）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QNode {
    pub value: u32,
    pub next: Option<usize>,
}

/// 排出対象キュー。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Queue {
    pub head: Option<usize>,
    pub current: Option<u32>,
    pub nodes: Vec<QNode>,
}

impl Queue {
    pub fn push_node(&mut self, value: u32) -> usize {
        self.nodes.push(QNode { value, next: None });
        self.nodes.len() - 1
    }
}

/// 0x006851c0: 先頭鎖か現在値がある間、現在値を解放し、先頭があれば取り出して
/// 現在値へ移し、対象処理を呼んでからその要素も解放する。先頭が無ければ現在値を消す。
/// 手順は log seam に文字列で記録する。
pub fn drain_queue(queue: &mut Queue, log: &mut dyn FnMut(String)) {
    while queue.head.is_some() || queue.current.is_some() {
        if let Some(cur) = queue.current {
            log(format!("release:{cur}"));
        }
        if let Some(p) = queue.head {
            let node = queue.nodes[p];
            queue.head = node.next;
            queue.current = Some(node.value);
            queue.nodes[p].next = None;
            log(format!("target:{}", node.value));
            log(format!("release:{}", node.value));
        } else {
            queue.current = None;
        }
    }
}

/// 投影結果の格納先。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProjData {
    pub visible: bool,
}

/// 0x0068df20: 投影 seam の結果が開区間 (0,1) の内側にあるときだけ可視とする。
/// 判定は正典どおり各比較の否定の積で書く。
pub fn project_point(data: &mut ProjData, project: &mut dyn FnMut() -> (f32, f32)) -> bool {
    let (x, y) = project();
    if !(x <= 0.0) && !(y <= 0.0) && !(x >= 1.0) && !(y >= 1.0) {
        data.visible = true;
        return true;
    }
    data.visible = false;
    false
}

/// 0x00685400: 単一インスタンスが無ければ生成 seam で作り、既存を返す。
pub fn get_singleton(state: &mut Option<u32>, create: &mut dyn FnMut() -> u32) -> u32 {
    if state.is_none() {
        *state = Some(create());
    }
    state.unwrap()
}

/// 0x00698310: ゲートが開いているか、モードが 3 でなく状態が 4 のときは何もしない。
/// 武器種別が 1 でなく確認 seam が成功すれば再生する。後続の3呼び出しは無条件。
pub fn anim_update(
    blocked: bool,
    mode: i32,
    state: i32,
    weapon_kind: i32,
    check_ok: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if blocked {
        return;
    }
    if mode != 3 || state == 4 {
        return;
    }
    // 再生だけが条件の内側。後続の3呼び出しは無条件。
    if weapon_kind != 1 && check_ok {
        log("play");
    }
    log("call17");
    log("move");
    log("follow");
}

/// 0x006982c0: 保持フラグが無ければ何もしない。要素 1..3 を隠し、
/// 位置が正ならその要素だけ表示へ戻す。
pub fn hide_siblings(flags: &mut [u32; 4], present: bool, index: usize) {
    if !present {
        return;
    }
    flags[1] |= 1;
    flags[2] |= 1;
    flags[3] |= 1;
    if index > 0 && index < 4 {
        flags[index] &= !1u32;
    }
}

/// 0x00680660: パラメータ bit0 でオフセット（0xa8 / 0x50）を選び、生値から引いた
/// 表示値を求め、再描画 seam と結果取得 seam を経て呼び出し引数を組み立てる。
/// 戻り値は (param1, value, result, offset, flag) の組。
pub fn compute_display_value(
    param1: i32,
    param2: u8,
    raw: u32,
    refresh: &mut dyn FnMut(),
    query: &mut dyn FnMut() -> u32,
) -> (i32, u32, u32, i32, u32) {
    let offset: i32 = if (param2 & 1) != 0 { 0xa8 } else { 0x50 };
    let value = raw.wrapping_sub(offset as u32);
    refresh();
    let result = query();
    (param1, value, result, offset, ((param2 >> 1) & 1) as u32)
}
