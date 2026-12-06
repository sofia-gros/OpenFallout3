//! 第四群: 平面反射カメラ、ワーカーループ、子更新、カメラリセット、
//! ポインタリストへの一意追加。未同定の呼び先は seam として受け取る。

/// 3 次元点。
pub type Point3 = [f32; 3];

fn add(a: Point3, b: Point3) -> Point3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Point3, b: Point3) -> Point3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Point3, s: f32) -> Point3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Point3, b: Point3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn neg(a: Point3) -> Point3 {
    [-a[0], -a[1], -a[2]]
}

/// 原典の内側の伸縮処理: 長さの二乗 d が正なら各成分へ d を掛ける。
fn stretch(mut v: Point3) -> Point3 {
    let d = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if d > 0.0 {
        v[0] *= d;
        v[1] *= d;
        v[2] *= d;
    }
    v
}

/// 0x00aab8c0: 元カメラのワールド回転から列 0 (方向)、列 2 (右)、
/// 列 1 (上) の順に取り、平面で平行移動を反射する。各方向は符号を
/// 整えてから伸縮処理を通し、法線 * (2 * (法線・v)) - v で反射する。
/// 先カメラのローカルへ平行移動・回転 (列 0=新方向、列 1=新上、
/// 列 2=新右)・拡縮の絶対値を書き、錐台設定 seam と更新 seam
/// (時刻 0・全フラグ false) を呼ぶ。
/// 回転行列は列優先の 9 要素 [列0, 列1, 列2]。
#[allow(clippy::too_many_arguments)]
pub fn reflect_camera(
    src_world_rotate: [f32; 9],
    src_world_translate: Point3,
    src_world_scale: f32,
    plane_normal: Point3,
    plane_constant: f32,
    dst_local_rotate: &mut [f32; 9],
    dst_local_translate: &mut Point3,
    dst_local_scale: &mut f32,
    set_frustum: &mut dyn FnMut(),
    update: &mut dyn FnMut(f32, [bool; 5]),
) {
    let col = |m: &[f32; 9], c: usize| -> Point3 { [m[c * 3], m[c * 3 + 1], m[c * 3 + 2]] };
    let dir = col(&src_world_rotate, 0);
    let right = col(&src_world_rotate, 2);
    let up = col(&src_world_rotate, 1);

    let distance = dot(plane_normal, src_world_translate) - plane_constant;
    let new_trans = add(
        src_world_translate,
        scale(neg(plane_normal), 2.0 * distance),
    );

    let v = stretch(neg(dir));
    let new_dir = sub(scale(plane_normal, 2.0 * dot(plane_normal, v)), v);
    let v = stretch(neg(right));
    let new_right = sub(scale(plane_normal, 2.0 * dot(plane_normal, v)), v);
    let v = stretch(up);
    let new_up = sub(scale(plane_normal, 2.0 * dot(plane_normal, v)), v);

    let set_col = |m: &mut [f32; 9], c: usize, v: Point3| {
        m[c * 3] = v[0];
        m[c * 3 + 1] = v[1];
        m[c * 3 + 2] = v[2];
    };
    set_col(dst_local_rotate, 0, new_dir);
    set_col(dst_local_rotate, 1, new_up);
    set_col(dst_local_rotate, 2, new_right);
    *dst_local_translate = new_trans;
    *dst_local_scale = src_world_scale.abs();
    set_frustum();
    update(0.0, [false; 5]);
}

/// ジョブ (0x00aa3eb0)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Job {
    pub field08: i32,
    pub flags: u8,
}

impl Job {
    /// 解放 seam を呼び、フラグの下位 2 ビットを落とし、field08 を 0 にする。
    pub fn clear(&mut self, release: &mut dyn FnMut()) {
        release();
        self.flags &= 0xfc;
        self.field08 = 0;
    }
}

/// ワーカーの seam 群。
pub struct WorkerIo<'a> {
    /// 停止フラグを読む seam (1 で停止)。
    pub stop_flag: &'a mut dyn FnMut() -> u8,
    /// 起床ロック seam。
    pub wake_lock: &'a mut dyn FnMut(),
    /// ロックの無期限待ちでない確認 seam。時間切れ (0x102) なら true。
    pub lock_timed_out: &'a mut dyn FnMut() -> bool,
    /// ロック取得 seam。
    pub lock: &'a mut dyn FnMut(),
    /// ロック解放 seam。
    pub unlock: &'a mut dyn FnMut(),
    /// ジョブ解放 seam (ジョブ消去時)。
    pub job_release: &'a mut dyn FnMut(),
    /// ジョブ取得 seam (本体に含まれる取得関数): 余分な値を 0 にし、
    /// 初回でなくジョブのフラグ bit0 が無ければ None。あれば所有者の
    /// 保持タスクを返し、その有無が成否になる。
    pub get_job: &'a mut dyn FnMut(&Job, &mut i64, bool) -> Option<u32>,
    /// タスク状態を読む seam。
    pub task_state: &'a mut dyn FnMut(u32) -> i32,
    /// タスク開始試行 seam (状態 1 から 3 への交換が成功したら true)。
    pub task_try_start: &'a mut dyn FnMut(u32) -> bool,
    /// タスク解放 seam (スコープ終了時)。
    pub task_release: &'a mut dyn FnMut(u32),
    /// 実行 seam。
    pub run_task: &'a mut dyn FnMut(u32),
    /// 完了 seam。
    pub finish_task: &'a mut dyn FnMut(u32),
}

/// 0x00aa3eb0: 停止フラグが 1 でない間、起床ロックを取り、内側ループを
/// 回す。内側ではロック待ちが時間切れならロックを取り直してジョブを
/// 消去し、ジョブ取得 seam を試す。タスクが取れて状態が 1 で開始試行が
/// 成功すれば実行・完了 seam を呼び busy にする。取得できずジョブの
/// フラグ bit1 が無ければジョブを消去して busy を落とす。各反復の最後に
/// タスク参照を解放しロックを外す。フラグ bit1 が立つまで内側を繰り返す。
pub fn worker_loop(io: &mut WorkerIo) {
    while (io.stop_flag)() != 1 {
        (io.wake_lock)();
        let mut job = Job::default();
        let mut busy = false;
        loop {
            if (io.lock_timed_out)() {
                (io.lock)();
                job.clear(io.job_release);
            }
            let mut extra: i64 = 0;
            let task = (io.get_job)(&job, &mut extra, !busy);
            match task {
                Some(t) => {
                    if (io.task_state)(t) == 1 && (io.task_try_start)(t) {
                        busy = true;
                        (io.run_task)(t);
                        (io.finish_task)(t);
                    }
                }
                None => {
                    if job.flags & 2 == 0 {
                        job.clear(io.job_release);
                        busy = false;
                    }
                }
            }
            if let Some(t) = task {
                (io.task_release)(t);
            }
            (io.unlock)();
            if job.flags & 2 != 0 {
                break;
            }
        }
    }
}

/// 更新文脈 (0x00aaa400)。
#[derive(Clone, Copy, Debug, Default)]
pub struct UpdateContext {
    pub state: i32,
    /// 文脈 +0x2c の引数値 (テスト seam へ渡る)。
    pub arg_at_2c: u32,
}

/// 境界テスト対象。
#[derive(Clone, Copy, Debug, Default)]
pub struct BoundTester {
    pub state: i32,
}

/// 0x00aaa400: 無効なら何もしない。文脈状態が 3 でも 1 でもない場合、
/// 参照対象があればその状態を読む。文脈状態が 4 ならテスト seam の
/// 結果で受理と状態 (1 か 2) を決める。状態 0 ならテスト seam を呼び
/// 結果で対象の状態を 1 か 2 に書き、状態 1 なら受理、他は不受理。
/// 不受理なら戻る。文脈状態が 3 でなければ置換状態を文脈へ書き、
/// 子を順に (無い子は飛ばして) 更新 seam へ渡し、最後に文脈状態を
/// 元へ戻す。
#[allow(clippy::too_many_arguments)]
pub fn update_children(
    enabled: u16,
    replacement: i32,
    reference: Option<&mut BoundTester>,
    children: &[Option<u32>],
    context: &mut UpdateContext,
    test: &mut dyn FnMut(&mut BoundTester, u32) -> bool,
    update_child: &mut dyn FnMut(u32, &mut UpdateContext),
) {
    if enabled == 0 {
        return;
    }
    let old_state = context.state;
    let mut accepted = true;
    if old_state != 3 && old_state != 1 {
        if let Some(tester) = reference {
            let mut state2 = tester.state;
            if context.state == 4 {
                accepted = test(tester, context.arg_at_2c);
                state2 = if accepted { 1 } else { 2 };
            }
            match state2 {
                0 => {
                    accepted = test(tester, context.arg_at_2c);
                    tester.state = if accepted { 1 } else { 2 };
                }
                1 => {
                    accepted = true;
                }
                _ => {
                    accepted = false;
                }
            }
        }
    }
    if !accepted {
        return;
    }
    if old_state != 3 {
        context.state = replacement;
    }
    for child in children.iter().flatten() {
        update_child(*child, context);
    }
    context.state = old_state;
}

/// 0x00aaee20: ビューポートへ (左 0, 右 1, 上 1, 下 0) を書き、適用 seam
/// を (フィールド 0xbc の値, 1, なし, 0) で呼ぶ。
pub fn reset_camera_viewport(
    viewport: &mut [f32; 4],
    field_bc: f32,
    apply: &mut dyn FnMut(f32, u8, Option<u32>, u8),
) {
    *viewport = [0.0, 1.0, 1.0, 0.0];
    apply(field_bc, 1, None, 0);
}

/// ポインタリスト (0x00ab4120 / 0x00ab7320 共通の形)。
#[derive(Clone, Debug, Default)]
pub struct PtrList {
    pub elements: Vec<u32>,
    pub alloc_count: u32,
}

impl PtrList {
    /// 先頭から線形に探し、最初に一致した位置があるかを返す。
    pub fn contains(&self, value: u32) -> bool {
        self.elements.iter().any(|e| *e == value)
    }

    /// 末尾追加: ノード確保 seam 相当として確保数を数え、要素を末尾へ置く。
    pub fn append(&mut self, value: u32) {
        self.alloc_count += 1;
        self.elements.push(value);
    }
}

/// 0x00ab4120: 対象が 0 でなく、リストに無ければ追加する。追加される
/// 要素の参照は正味 +1 (追加 seam が保持する)。
pub fn add_unique_guarded(list: &mut PtrList, object: u32, incref: &mut dyn FnMut(u32)) {
    if object != 0 && !list.contains(object) {
        list.append(object);
        incref(object);
    }
}

/// 0x00ab7320: 対象がリストに無ければ追加する (0 の検査は無い)。
/// 一時要素の生成・複写・破棄を経て参照は正味 +1。
pub fn add_unique(list: &mut PtrList, object: u32, incref: &mut dyn FnMut(u32)) {
    if !list.contains(object) {
        list.append(object);
        incref(object);
    }
}
