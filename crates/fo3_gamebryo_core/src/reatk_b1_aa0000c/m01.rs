//! 第一群: 生成・スポーン・参照スコープ・所有者検索・カリング初期化。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// 0x00ab5de0: ノードを生成し、初期化 seam へ引数を渡し、最後の仮想呼び出し
/// seam を呼んでから生成物を返す。
pub fn create_node(
    arg: i32,
    create: &mut dyn FnMut() -> u32,
    init: &mut dyn FnMut(u32, i32),
    final_call: &mut dyn FnMut(u32),
) -> u32 {
    let node = create();
    init(node, arg);
    final_call(node);
    node
}

/// 0x00aa68a0: 第2引数が 0 なら読み込み seam (引数, 0, 0x2800) で得る。
/// 得られた識別子が 0 でなければ、バッファへ書き込み seam (サイズ 0x104)、
/// 解放 seam、判定 seam の順に呼び、最後に破棄 seam (識別子, 1) を呼ぶ。
/// 戻り値は判定 seam の結果で、識別子が得られなければ false。
pub fn load_spawn(
    a1: u32,
    mut a2: u32,
    load: &mut dyn FnMut(u32, u32, u32) -> u32,
    fill: &mut dyn FnMut(&mut [u8; 260], u32),
    release: &mut dyn FnMut(&mut [u8; 260]),
    check: &mut dyn FnMut(u32) -> bool,
    destroy: &mut dyn FnMut(u32, i32),
) -> bool {
    if a2 == 0 {
        a2 = load(a1, 0, 0x2800);
    }
    let mut result = false;
    if a2 != 0 {
        let mut buffer = [0u8; 260];
        fill(&mut buffer, a1);
        release(&mut buffer);
        result = check(a2);
        destroy(a2, 1);
    }
    result
}

/// 参照対象 (0x00aae3d0 / 0x00aae450 共通の形)。
#[derive(Clone, Debug, Default)]
pub struct RefTarget {
    pub ref_count: std::cell::Cell<i32>,
    pub delete_calls: std::cell::Cell<i32>,
}

fn fetch_scoped(arg: i32, get: &mut dyn FnMut(i32) -> Option<RefTarget>) {
    // スコープ参照は初期値 0 で作られ、取得 seam が対象を書き込む。
    // スコープ終了時に、対象があれば参照を減らし、0 になれば削除 seam 相当の
    // 記録 (delete_calls) を残す。
    let target = get(arg);
    if let Some(t) = target {
        let after = t.ref_count.get() - 1;
        t.ref_count.set(after);
        if after == 0 {
            t.delete_calls.set(t.delete_calls.get() + 1);
        }
    }
}

/// 0x00aae3d0: 取得 seam でスコープ参照へ対象を取り込むだけの関数。
/// 取り込まれた対象は関数終了時に解放される。
pub fn fetch_scoped_a(arg: i32, get: &mut dyn FnMut(i32) -> Option<RefTarget>) {
    fetch_scoped(arg, get)
}

/// 0x00aae450: 0x00aae3d0 と同形の別所有者版。
pub fn fetch_scoped_b(arg: i32, get: &mut dyn FnMut(i32) -> Option<RefTarget>) {
    fetch_scoped(arg, get)
}

/// 参照オブジェクト (0x00ab4310)。
#[derive(Debug, Default)]
pub struct RefObj {
    pub ref_count: i32,
    pub delete_calls: i32,
}

fn incref(obj: &std::rc::Rc<std::cell::RefCell<RefObj>>) {
    obj.borrow_mut().ref_count += 1;
}

fn decref(obj: &std::rc::Rc<std::cell::RefCell<RefObj>>) {
    let mut o = obj.borrow_mut();
    o.ref_count -= 1;
    if o.ref_count == 0 {
        o.delete_calls += 1;
    }
}

/// 0x00ab4310: 対象があれば一時ポインタ (参照+1) を作り、配列追加 seam の
/// 決める位置へ代入 (空きスロットへの代入で参照+1) し、一時ポインタの
/// 破棄 (参照-1) を経て終わる。純増は +1。
/// 配列追加の内訳: 位置取得 seam、空きスロット生成、代入。
pub fn add_object(
    object: Option<std::rc::Rc<std::cell::RefCell<RefObj>>>,
    slots: &mut Vec<Option<std::rc::Rc<std::cell::RefCell<RefObj>>>>,
    next_index: &mut dyn FnMut() -> usize,
) {
    if let Some(obj) = object {
        incref(&obj);
        let index = next_index();
        if index >= slots.len() {
            slots.resize(index + 1, None);
        }
        // 代入先は生成直後の空きスロットなので、旧対象の解放は起きない。
        slots[index] = Some(obj.clone());
        incref(&obj);
        decref(&obj);
    }
}

/// 0x00aab440: 所有者と第2引数の対象が両方なければ 0。型変換 seam で得た
/// ノードがあれば、その子 (フィールド 0x78) の照会 seam を呼び、非 0 なら
/// それを返す。フォールバック指定があれば所有者自身の照会 seam を呼び、
/// なければ 0 を返す。
/// 注記: 原典は子の存在を検査せずに子へアクセスする。子が無い場合は
/// 未定義動作に当たるため、seam はノードがある場合に子を返す契約とする。
pub fn lookup_owner(
    owner: Option<u32>,
    target: Option<u32>,
    fallback_flag: u8,
    cast_node: &mut dyn FnMut(u32) -> Option<u32>,
    child_of: &mut dyn FnMut(u32) -> u32,
    child_query: &mut dyn FnMut(u32, Option<u32>) -> i32,
    owner_query: &mut dyn FnMut(Option<u32>) -> i32,
) -> i32 {
    if owner.is_none() || target.is_none() {
        return 0;
    }
    let owner_id = owner.unwrap();
    if let Some(node) = cast_node(owner_id) {
        let child = child_of(node);
        let r = child_query(child, target);
        if r != 0 {
            return r;
        }
    }
    if fallback_flag != 0 {
        return owner_query(target);
    }
    0
}

/// 平面配列のサイズ管理 (0x00aa8410 の内側の配列)。
#[derive(Clone, Debug, Default)]
pub struct PlanesArray {
    pub size: u32,
    pub alloc: u32,
    pub has_buffer: bool,
}

impl PlanesArray {
    /// サイズ設定: 拡大時は確保 seam か再確保 seam の後に未構築分の構築
    /// seam を呼ぶ。縮小時は解放指定があり新サイズが確保数の 1/4 以下なら
    /// 再確保 seam で縮める。同サイズでも構築 seam は呼ばれる (件数 0)。
    pub fn set_size(
        &mut self,
        new_size: u32,
        free_flag: bool,
        allocate: &mut dyn FnMut(u32),
        regrow: &mut dyn FnMut(u32, u32),
        construct: &mut dyn FnMut(u32, u32),
    ) {
        if new_size > self.alloc {
            if self.alloc == 0 {
                allocate(new_size);
                self.has_buffer = true;
                self.alloc = new_size;
            } else {
                regrow(new_size, self.size);
                self.alloc = new_size;
            }
            construct(self.size, new_size - self.size);
            self.size = new_size;
        } else if new_size < self.size {
            self.size = new_size;
            if free_flag && new_size <= self.alloc / 4 {
                regrow(new_size, new_size);
                self.alloc = new_size;
            }
        } else {
            construct(self.size, new_size - self.size);
            self.size = new_size;
        }
    }
}

/// 操作配列のサイズ管理 (構築 seam が無い版)。
#[derive(Clone, Debug, Default)]
pub struct OpsArray {
    pub size: u32,
    pub alloc: u32,
    pub has_buffer: bool,
}

impl OpsArray {
    /// 平面配列と同形だが、拡大・同サイズ時に構築 seam は呼ばれない。
    pub fn set_size(
        &mut self,
        new_size: u32,
        free_flag: bool,
        allocate: &mut dyn FnMut(u32),
        regrow: &mut dyn FnMut(u32, u32),
    ) {
        if new_size > self.alloc {
            if self.alloc == 0 {
                allocate(new_size);
                self.has_buffer = true;
                self.alloc = new_size;
            } else {
                regrow(new_size, self.size);
                self.alloc = new_size;
            }
            self.size = new_size;
        } else if new_size < self.size {
            self.size = new_size;
            if free_flag && new_size <= self.alloc / 4 {
                regrow(new_size, new_size);
                self.alloc = new_size;
            }
        } else {
            self.size = new_size;
        }
    }
}

/// カリング対象の初期状態 (0x00aa8410 の構築)。
#[derive(Clone, Debug, Default)]
pub struct Culler {
    pub flag0: bool,
    pub planes: PlanesArray,
    pub ops: OpsArray,
    pub field24: i32,
    pub field28: i32,
    pub point: [f32; 3],
    pub field2c: i32,
    pub flag_a0: bool,
    /// 錐台の有効平面マスク。構築時は 0x3f。
    pub frustum_active: u32,
}

impl Culler {
    /// 構築順: 錐台マスク 0x3f と空配列が先に用意され、本体では
    /// field24=0、field28=0、点=大域点 seam 値、平面配列サイズ 4、
    /// 操作配列サイズ 10、flag0=false、field2c=0、flag_a0=false の順。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        global_point: [f32; 3],
        planes_allocate: &mut dyn FnMut(u32),
        planes_regrow: &mut dyn FnMut(u32, u32),
        planes_construct: &mut dyn FnMut(u32, u32),
        ops_allocate: &mut dyn FnMut(u32),
        ops_regrow: &mut dyn FnMut(u32, u32),
    ) -> Self {
        let mut c = Culler {
            frustum_active: 0x3f,
            ..Default::default()
        };
        c.field24 = 0;
        c.field28 = 0;
        c.point = global_point;
        c.planes.set_size(4, true, planes_allocate, planes_regrow, planes_construct);
        c.ops.set_size(10, true, ops_allocate, ops_regrow);
        c.flag0 = false;
        c.field2c = 0;
        c.flag_a0 = false;
        c
    }
}

/// 子を持つ所有者 (0x00aae130)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ChildHolder {
    pub flags: u32,
    /// 子オブジェクトの識別子。
    pub child: u32,
    /// 記述子 (データ識別子, サイズ, 容量)。構築時は全て 0。
    pub descriptor: (u32, u32, u32),
    pub value: i32,
}

impl ChildHolder {
    /// 0x00aae130: 基底構築 seam (引数 0) の後、子を生成 seam で作り、
    /// フラグへ 0x800 を立て、入力値を保持する。
    pub fn new(
        input: i32,
        base_init: &mut dyn FnMut(u32),
        create_child: &mut dyn FnMut() -> u32,
    ) -> Self {
        base_init(0);
        let mut holder = ChildHolder::default();
        holder.child = create_child();
        holder.flags |= 0x800;
        holder.value = input;
        holder
    }
}
