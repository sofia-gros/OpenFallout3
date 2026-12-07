//! メニューオブジェクトの初期化と登録リストへの追加。

/// 登録リスト: 現在の先頭オブジェクトと、差し替え時に積まれる旧先頭の連鎖。
#[derive(Default, Clone, Debug)]
pub struct Registry {
    /// 現在登録されているオブジェクト id。
    pub current: Option<u32>,
    /// (旧先頭 id, その時点の連鎖先) の列。
    pub nodes: Vec<(u32, Option<u32>)>,
    /// 連鎖の先頭。
    pub head: Option<u32>,
}

/// 旧先頭があればそれを包むノードを連鎖の先頭へ積み、現在を this に差し替える。
pub fn register_menu(registry: &mut Registry, this_id: u32) {
    if let Some(prev) = registry.current {
        let next = registry.head;
        registry.nodes.push((prev, next));
        registry.head = Some(prev);
    }
    registry.current = Some(this_id);
}

/// 標準メニューの基礎フィールド（座標 0、状態 0、モード 1）。
#[derive(Default, Clone, Debug)]
pub struct MenuBase {
    /// x 座標。
    pub x: f32,
    /// y 座標。
    pub y: f32,
    /// z 座標。
    pub z: f32,
    /// フィールド 0x0c。
    pub field0c: i32,
    /// フィールド 0x10。
    pub field10: i32,
    /// フィールド 0x14。
    pub field14: i32,
    /// フィールド 0x18。
    pub field18: i32,
    /// 状態 0x1c。
    pub state1c: i32,
    /// モード（初期値 1）。
    pub mode: i32,
}

impl MenuBase {
    /// 基礎フィールドを初期化して登録する。
    pub fn new_registered(registry: &mut Registry, this_id: u32) -> Self {
        let mut s = Self::default();
        s.mode = 1;
        register_menu(registry, this_id);
        s
    }
}

/// 参照リスト型の基礎フィールド（フラグ初期値 1）。
#[derive(Default, Clone, Debug)]
pub struct ReferenceListBase {
    /// x 座標。
    pub x: f32,
    /// y 座標。
    pub y: f32,
    /// z 座標。
    pub z: f32,
    /// フィールド 0x0c。
    pub field0c: i32,
    /// フィールド 0x10。
    pub field10: i32,
    /// フィールド 0x14。
    pub field14: i32,
    /// フィールド 0x18。
    pub field18: i32,
    /// フィールド 0x1c。
    pub field1c: i32,
    /// フラグ（初期値 1）。
    pub flags: i32,
}

impl ReferenceListBase {
    /// 初期化して登録する。
    pub fn new_registered(registry: &mut Registry, this_id: u32) -> Self {
        let mut s = Self::default();
        s.flags = 1;
        register_menu(registry, this_id);
        s
    }
}

/// 拡張基礎フィールド（float 3 つ追加、末尾フラグ 1）。
#[derive(Default, Clone, Debug)]
pub struct ExtendedBase {
    /// フィールド 0x0c。
    pub field0c: i32,
    /// フィールド 0x10。
    pub field10: i32,
    /// フィールド 0x14。
    pub field14: i32,
    /// フィールド 0x18。
    pub field18: i32,
    /// フィールド 0x1c。
    pub field1c: i32,
    /// フィールド 0x20。
    pub field20: f32,
    /// フィールド 0x24。
    pub field24: f32,
    /// フィールド 0x28。
    pub field28: f32,
    /// 末尾フラグ（初期値 1）。
    pub flag2c: i32,
}

impl ExtendedBase {
    /// 初期化して登録する（登録は register_menu と同一手順）。
    pub fn new_registered(registry: &mut Registry, this_id: u32) -> Self {
        let mut s = Self::default();
        s.flag2c = 1;
        register_menu(registry, this_id);
        s
    }
    /// 初期化してリスト先頭へ追加する型（登録手順が AddHead 形式のバリアント）。
    pub fn new_head_added(list: &mut Vec<u32>, this_id: u32) -> Self {
        let mut s = Self::default();
        s.flag2c = 1;
        list.insert(0, this_id);
        s
    }
}

/// 名前解決シームで trait 名 id を 4 つ解決して保持する初期化（修理メニュー型）。
pub fn resolve_repair_trait_names(resolve: impl Fn(&str) -> i32) -> [i32; 4] {
    [
        resolve("_Title"),
        resolve("_Value"),
        resolve("_enabled"),
        resolve("_IsRepairItem"),
    ]
}

/// 名前解決シームで trait 名 id を 4 つ解決する初期化（価格表示型）と末尾フィールド 0 初期化。
pub fn resolve_price_trait_names(resolve: impl Fn(&str) -> i32) -> ([i32; 4], i32) {
    (
        [
            resolve("_Title"),
            resolve("_Value"),
            resolve("_RepairCost"),
            resolve("_CanRepair"),
        ],
        0,
    )
}

/// 単一の trait 名を解決して保持する初期化（メンバ初期値つき）。
pub fn resolve_single_trait_name(resolve: impl Fn(&str) -> i32, name: &str) -> (i32, [f32; 2], [bool; 2]) {
    (resolve(name), [0.0, 0.0], [false, false])
}

/// 空のコンストラクタ（何もしない）。
pub fn empty_construct() {}

/// 破棄時にスマートポインタフィールドへ 0 を代入する。
/// 代入は、旧ポインタが非 null ならその参照カウントを
/// アトミックにデクリメントし、0 になれば削除シームを呼ぶ
/// （ポインタ型の代入演算子の意味論）。その後にフィールドを 0 にする。
pub fn destruct_clear_field(field: &mut i32, ref_count: Option<&mut i32>, delete_this: impl FnOnce()) {
    if *field != 0 {
        if let Some(count) = ref_count {
            *count = count.wrapping_sub(1);
            if *count == 0 {
                delete_this();
            }
        }
    }
    *field = 0;
}

/// 破棄時にバッファ解放シームを呼び、バッファ参照を空にする。
pub fn destruct_free_buffer<T>(buffer: &mut Option<T>, free: impl Fn(T)) {
    if let Some(b) = buffer.take() {
        free(b);
    }
}

/// 破棄時に子を削除（存在する場合）し、一覧消去シームを呼ぶ。
pub fn destruct_delete_child_and_clear<T>(child: &mut Option<T>, delete: impl Fn(T), clear: impl FnOnce()) {
    if let Some(c) = child.take() {
        delete(c);
    }
    clear();
}

/// 破棄時に消去シームだけを呼ぶ。
pub fn destruct_call_clear(clear: impl FnOnce()) {
    clear();
}

/// 基礎初期化シーム・リスト初期化シームを順に呼び、全体状態へ 255 を書く初期化。
pub fn construct_menu_with_state(base_init: impl FnOnce(), list_init: impl FnOnce(), global_state: &mut u8) {
    base_init();
    list_init();
    *global_state = 255;
}
