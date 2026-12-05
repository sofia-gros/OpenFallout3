//! 終了時クリーンアップ登録サンク群 (G-D 系統 44 件)。
//!
//! 原典では、44 件の初期化関数がそれぞれ専用のクリーンアップ関数を
//! 終了時登録ラッパー経由で 1 件ずつ登録する (各行の本体は
//! 「サンクを push して登録ラッパーを呼び、pop して ret」の 4 命令で
//! 全件同一)。登録されたクリーンアップは終了時に登録と逆順 (LIFO)
//! に実行される。本モジュールはその 44 件を、対象オブジェクトの
//! モデル化された静的状態とともに再現する。
//!
//! 対象オブジェクトはいずれも静的領域でゼロ初期化されており、構築と
//! 投入は所有側ユニットの領分である。
//! SEAM-GD1-OWNER: GD-1 の各オブジェクトの構築 / 投入はモデル化
//! しない。状態は静的初期化どおり空から始まり、所有側はテスト用
//! 投入関数 (set / push 系) 経由で観測可能な状態を差し込める。
//! 空の状態でのクリーンアップは原典でもゼロ化のみの無作用になる。
//! SEAM-GD1-DTOR: 他ユニットの行であるデストラクタ本体 (複合型の
//! メンバ破棄、仮想ディスパッチ付き型) は、観測可能なフィールド
//! レベルでのみモデル化する (呼び出し発生と順序はイベントで観測
//! できる)。その行自体の分類は変えない。
//! SEAM-GD2-POINTEE: GD-2 のポインティ具象型は所有側ユニットの型
//! であるため、モデルは存在・参照カウンタ (+0x04)・仮想削除
//! デストラクタの発火だけを持つ。
//!
//! 共有プール解放 (全 GD-1 リスト解体 / +0x28 リスト / GD-3 文字列
//! で共通に呼ばれる解放関数) は 1 つのヘルパーに集約し、呼び出し
//! ごとに解放対象 ID をイベントへ記録する。

use std::sync::Mutex;

/// クリーンアップの観測イベント (テストピン: 条件付きの store /
/// call は全てこのイベント列で観測する)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GdEvent {
    /// 共有プールへノード / バッファを解放した (対象 ID)。
    PoolFree(u32),
    /// リストノードの +0x00 フィールドをゼロ化した (ノード ID)。
    ListNodeFieldCleared(u32),
    /// 複合型のメンバデストラクタを呼んだ (オブジェクトアドレス)。
    MemberDestructor(u32),
    /// +0x28 リスト要素の要素デストラクタを呼んだ (要素 ID)。
    ElementDestructor(u32),
    /// 参照カウンタを 1 減らした (ポインティ ID、減算後の値)。
    RefCountDecremented(u32, i32),
    /// 参照カウンタが 0 になり仮想削除デストラクタを呼んだ
    /// (ポインティ ID)。
    VirtualDestructor(u32),
    /// コンテナ要素を共有集合から取り除いた (要素 ID)。
    ContainerElementRemoved(u32),
    /// コンテナ要素を共有フリーリストへ積んだ (要素 ID)。
    ContainerElementRecycled(u32),
    /// 共有フリーリストの残数が 0 になりフラッシュ呼び出しが走った。
    SharedSetFlushed,
    /// 文字列バッファを共有プールへ解放した (オブジェクトアドレス)。
    StringBufferFreed(u32),
    /// 文字列オブジェクトのワードフィールドをゼロ化した
    /// (オブジェクトアドレス、オフセット)。
    StringWordCleared(u32, u32),
    /// 特殊文字列オブジェクトの vtable スロットへ基底 vtable を
    /// 書き戻した (オブジェクトアドレス)。
    VtableReset(u32),
    /// 特殊文字列オブジェクトのメンバ解放関数を呼んだ
    /// (オブジェクトアドレス)。
    MemberBufferReleased(u32),
    /// 特殊文字列オブジェクトのワードフィールドをゼロ化した
    /// (オブジェクトアドレス、オフセット)。
    SpecialWordCleared(u32, u32),
    /// クリーンアップ 1 件が実行された (台帳行番号)。LIFO 順の
    /// 観測用。
    CleanupRan(u32),
}

/// 観測イベント列 (発生順)。
static GD_EVENTS: Mutex<Vec<GdEvent>> = Mutex::new(Vec::new());

fn record_event(event: GdEvent) {
    GD_EVENTS.lock().unwrap().push(event);
}

/// 観測イベント列の複製を返す。
pub fn gd_event_log() -> Vec<GdEvent> {
    GD_EVENTS.lock().unwrap().clone()
}

/// 観測イベント列を空にする。
pub fn clear_gd_event_log() {
    GD_EVENTS.lock().unwrap().clear();
}

/// 共有プール解放ヘルパー: 解放対象を記録する。全呼び出し箇所で
/// 意味は同一 (対象をプールへ返し、呼び出し順がそのまま残る)。
fn pool_free(id: u32) {
    record_event(GdEvent::PoolFree(id));
}

// ---------------------------------------------------------------------------
// 終了時クリーンアップ登録表 (全 44 件共通、登録順保持、実行は LIFO)
// ---------------------------------------------------------------------------

/// 登録表の要素: どの行のクリーンアップか。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GdCleanup {
    /// GD-1 リスト解体 (リスト表の添字)。
    ListTeardown(usize),
    /// GD-1 コンテナ一括クリア (コンテナ表の添字)。
    ContainerClear(usize),
    /// GD-1 複合型 (メンバ破棄 + リスト解体)。
    Composite,
    /// GD-1 メンバ破棄 + 仮想ディスパッチ。
    MemberAndVirtual,
    /// GD-1 +0x28 リンクのリスト解体。
    OffsetListTeardown,
    /// GD-2 ヒープ参照カウンタ解放 (ポインタスロット表の添字)。
    RefCountRelease(usize),
    /// GD-3 文字列解放 (文字列表の添字)。
    StringFree(usize),
    /// GD-3 特殊文字列 (vtable 書き戻し + メンバ解放)。
    SpecialString,
    /// GD-3 空サンク (ret のみ)。
    Empty,
}

impl GdCleanup {
    /// この要素に対応する台帳行番号。
    fn ledger_line(self) -> u32 {
        match self {
            GdCleanup::ListTeardown(index) => GD1_LIST_LINES[index],
            GdCleanup::ContainerClear(index) => GD1_CONTAINER_LINES[index],
            GdCleanup::Composite => 25,
            GdCleanup::MemberAndVirtual => 614,
            GdCleanup::OffsetListTeardown => 690,
            GdCleanup::RefCountRelease(index) => GD2_LINES[index],
            GdCleanup::StringFree(index) => GD3_STRING_LINES[index],
            GdCleanup::SpecialString => 261,
            GdCleanup::Empty => 628,
        }
    }
}

/// 終了時クリーンアップ登録表 (登録順)。
static GD_EXIT_CLEANUPS: Mutex<Vec<GdCleanup>> = Mutex::new(Vec::new());

fn register_gd_cleanup(cleanup: GdCleanup) {
    GD_EXIT_CLEANUPS.lock().unwrap().push(cleanup);
}

/// 登録済みクリーンアップ件数。
pub fn gd_registered_cleanup_count() -> usize {
    GD_EXIT_CLEANUPS.lock().unwrap().len()
}

/// 登録済みクリーンアップの台帳行番号列 (登録順)。
pub fn gd_registered_cleanup_lines() -> Vec<u32> {
    GD_EXIT_CLEANUPS
        .lock()
        .unwrap()
        .iter()
        .map(|cleanup| cleanup.ledger_line())
        .collect()
}

/// 登録済みのクリーンアップを登録と逆順 (LIFO) に全て実行する。
pub fn run_gd_exit_cleanups() {
    let cleanups = std::mem::take(&mut *GD_EXIT_CLEANUPS.lock().unwrap());
    for cleanup in cleanups.iter().rev() {
        record_event(GdEvent::CleanupRan(cleanup.ledger_line()));
        run_one_cleanup(*cleanup);
    }
}

fn run_one_cleanup(cleanup: GdCleanup) {
    match cleanup {
        GdCleanup::ListTeardown(index) => run_list_teardown(index),
        GdCleanup::ContainerClear(index) => run_container_clear(index),
        GdCleanup::Composite => run_composite_cleanup(),
        GdCleanup::MemberAndVirtual => run_member_and_virtual_cleanup(),
        GdCleanup::OffsetListTeardown => run_offset_list_teardown(),
        GdCleanup::RefCountRelease(index) => run_refcount_release(index),
        GdCleanup::StringFree(index) => run_string_free(index),
        GdCleanup::SpecialString => run_special_string_cleanup(),
        GdCleanup::Empty => {}
    }
}

// ---------------------------------------------------------------------------
// GD-1: mov/jmp 型 (21 件)。サンクは対象オブジェクトを ecx に入れて
// デストラクタへ跳ぶ。対象は全て静的ゼロ初期化。
// ---------------------------------------------------------------------------

/// リスト解体対象 13 件のオブジェクトアドレス (台帳行順)。
pub const GD1_LIST_OBJECTS: [u32; 13] = [
    0x0106_e1e0, 0x0106_e01c, 0x0106_e1c4, 0x0106_fffc, 0x0107_0338, 0x0107_1588, 0x0107_1590,
    0x0107_1bac, 0x0107_1bbc, 0x0107_1bc8, 0x0107_1bf0, 0x0107_2254, 0x0107_28f8,
];
/// リスト解体対象 13 件の台帳行番号。
const GD1_LIST_LINES: [u32; 13] = [258, 259, 260, 379, 388, 612, 613, 632, 633, 634, 635, 658, 698];

/// コンテナ一括クリア対象 5 件のオブジェクトアドレス (台帳行順)。
pub const GD1_CONTAINER_OBJECTS: [u32; 5] = [
    0x0106_ffc0, 0x0106_fe64, 0x0106_feb0, 0x0106_ff10, 0x0106_fe70,
];
/// コンテナ一括クリア対象 5 件の台帳行番号。
const GD1_CONTAINER_LINES: [u32; 5] = [369, 370, 371, 372, 377];

/// 複合型オブジェクトのアドレス (メンバ破棄 + リスト解体)。
pub const GD1_COMPOSITE_OBJECT: u32 = 0x0106_c778;
/// メンバ破棄 + 仮想ディスパッチ対象オブジェクトのアドレス。
pub const GD1_MEMBER_VIRTUAL_OBJECT: u32 = 0x0107_15b0;
/// +0x28 リンクのリスト解体対象オブジェクトのアドレス。
pub const GD1_OFFSET_LIST_OBJECT: u32 = 0x0107_2678;

/// リストノード (+0x00 フィールド、+0x04 次リンク)。
#[derive(Clone, Debug, PartialEq, Eq)]
struct ListNode {
    id: u32,
    field0: u32,
    next: Option<Box<ListNode>>,
}

/// リストオブジェクト (+0x00 フィールド、+0x04 先頭ノード)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ListObject {
    field0: u32,
    head: Option<Box<ListNode>>,
}

/// リスト解体: 先頭が無ければ +0x00 のゼロ化のみ。先頭があれば
/// ノードごとに (1) 次リンクを読み切り離す (2) ノード自身へ同じ
/// 解体を再帰適用する (切り離し済みのため +0x00 のゼロ化だけが
/// 起きる) (3) ノードを共有プールへ解放する、を鎖順に行い、
/// 最後にオブジェクトの +0x00 をゼロ化する。
fn teardown_list_object(object: &mut ListObject) {
    while let Some(mut node) = object.head.take() {
        object.head = node.next.take();
        // 再帰適用: ノードの鎖は切り離し済みなので +0x00 ゼロ化のみ。
        node.field0 = 0;
        record_event(GdEvent::ListNodeFieldCleared(node.id));
        pool_free(node.id);
    }
    object.field0 = 0;
}

/// リスト解体対象 13 件の静的状態 (全てゼロ初期化)。
static GD1_LISTS: Mutex<[ListObject; 13]> = Mutex::new([const { ListObject { field0: 0, head: None } }; 13]);

fn run_list_teardown(index: usize) {
    let mut lists = GD1_LISTS.lock().unwrap();
    teardown_list_object(&mut lists[index]);
}

/// SEAM-GD1-OWNER の投入口: リストへ末尾にノードを追加する。
pub fn gd1_list_push_node(index: usize, node_id: u32, node_field0: u32) {
    let mut lists = GD1_LISTS.lock().unwrap();
    let mut cursor = &mut lists[index].head;
    while let Some(node) = cursor {
        cursor = &mut node.next;
    }
    *cursor = Some(Box::new(ListNode {
        id: node_id,
        field0: node_field0,
        next: None,
    }));
}

/// SEAM-GD1-OWNER の投入口: リストオブジェクトの +0x00 を書く。
pub fn gd1_list_set_field0(index: usize, value: u32) {
    GD1_LISTS.lock().unwrap()[index].field0 = value;
}

/// リストオブジェクトの +0x00 現在値。
pub fn gd1_list_field0(index: usize) -> u32 {
    GD1_LISTS.lock().unwrap()[index].field0
}

/// リストに残っているノード ID 列 (鎖順)。
pub fn gd1_list_node_ids(index: usize) -> Vec<u32> {
    let lists = GD1_LISTS.lock().unwrap();
    let mut ids = Vec::new();
    let mut cursor = &lists[index].head;
    while let Some(node) = cursor {
        ids.push(node.id);
        cursor = &node.next;
    }
    ids
}

/// コンテナ要素 (+0x00 次リンク、+0x04 / +0x08 フィールド)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ContainerElement {
    id: u32,
    field4: u32,
    field8: u32,
}

/// コンテナオブジェクト (+0x00 先頭要素、+0x04 / +0x08 フィールド)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ContainerObject {
    field0: u32,
    field4: u32,
    field8: u32,
    elements: Vec<ContainerElement>,
}

/// コンテナ一括クリア対象 5 件の静的状態 (全てゼロ初期化)。
static GD1_CONTAINERS: Mutex<[ContainerObject; 5]> =
    Mutex::new([const { ContainerObject { field0: 0, field4: 0, field8: 0, elements: Vec::new() } }; 5]);

/// 共有フリーリストのモデル (先頭要素 ID 列と残数カウンタ)。
/// 原典では要素は +0x00 リンクで積まれ、カウンタは要素ごとに
/// 1 減り、0 になった時点で共有集合へのフラッシュ呼び出しが走る。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SharedFreeList {
    /// 積まれた要素 ID (先頭が最後に積まれた要素)。
    stack: Vec<u32>,
    /// 残数カウンタ。
    count: i32,
}

static SHARED_FREE_LIST: Mutex<SharedFreeList> =
    Mutex::new(SharedFreeList { stack: Vec::new(), count: 0 });

/// コンテナ一括クリア: 先頭から要素ごとに (1) +0x08 をゼロ化
/// (2) 共有集合からの除去呼び出し (3) +0x04 をゼロ化
/// (4) 要素を共有フリーリストへ積み残数を 1 減らす (0 になれば
/// フラッシュ呼び出し)、を鎖順に行う。最後にオブジェクトの
/// +0x08、+0x00、+0x04 をこの順でゼロ化する (要素が無い場合も
/// この 3 つのゼロ化は常に行われる)。
fn run_container_clear(index: usize) {
    let elements = {
        let mut containers = GD1_CONTAINERS.lock().unwrap();
        std::mem::take(&mut containers[index].elements)
    };
    for mut element in elements {
        element.field8 = 0;
        record_event(GdEvent::ContainerElementRemoved(element.id));
        element.field4 = 0;
        {
            let mut free_list = SHARED_FREE_LIST.lock().unwrap();
            free_list.stack.push(element.id);
            free_list.count = free_list.count.wrapping_sub(1);
            record_event(GdEvent::ContainerElementRecycled(element.id));
            if free_list.count == 0 {
                record_event(GdEvent::SharedSetFlushed);
            }
        }
    }
    let mut containers = GD1_CONTAINERS.lock().unwrap();
    containers[index].field8 = 0;
    containers[index].field0 = 0;
    containers[index].field4 = 0;
}

/// SEAM-GD1-OWNER の投入口: コンテナへ要素を追加する。
pub fn gd1_container_push_element(index: usize, element_id: u32, field4: u32, field8: u32) {
    GD1_CONTAINERS.lock().unwrap()[index].elements.push(ContainerElement {
        id: element_id,
        field4,
        field8,
    });
}

/// SEAM-GD1-OWNER の投入口: コンテナの 3 フィールドを書く。
pub fn gd1_container_set_fields(index: usize, field0: u32, field4: u32, field8: u32) {
    let mut containers = GD1_CONTAINERS.lock().unwrap();
    containers[index].field0 = field0;
    containers[index].field4 = field4;
    containers[index].field8 = field8;
}

/// コンテナの 3 フィールド現在値 (+0x00, +0x04, +0x08)。
pub fn gd1_container_fields(index: usize) -> (u32, u32, u32) {
    let containers = GD1_CONTAINERS.lock().unwrap();
    (
        containers[index].field0,
        containers[index].field4,
        containers[index].field8,
    )
}

/// コンテナに残っている要素 ID 列 (鎖順)。
pub fn gd1_container_element_ids(index: usize) -> Vec<u32> {
    GD1_CONTAINERS.lock().unwrap()[index]
        .elements
        .iter()
        .map(|element| element.id)
        .collect()
}

/// 共有フリーリストの残数カウンタを書く (原典では所有側の確保 /
/// 解放が維持するカウンタ)。
pub fn gd_set_shared_free_list_count(count: i32) {
    SHARED_FREE_LIST.lock().unwrap().count = count;
}

/// 共有フリーリストの残数カウンタ。
pub fn gd_shared_free_list_count() -> i32 {
    SHARED_FREE_LIST.lock().unwrap().count
}

/// 共有フリーリストへ積まれた要素 ID 列 (積まれた順)。
pub fn gd_shared_free_list_stack() -> Vec<u32> {
    SHARED_FREE_LIST.lock().unwrap().stack.clone()
}

/// 参照カウンタ付きポインティ (+0x00 vtable、+0x04 参照カウンタ)。
/// SEAM-GD2-POINTEE: 具象型は所有側の型であり、ここでは存在と
/// カウンタと仮想削除デストラクタの発火だけをモデル化する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RefCountedPointee {
    id: u32,
    ref_count: i32,
}

/// 参照カウンタ解放の共通手順: カウンタを 1 減らし (原典は
/// インポートされた interlocked decrement)、結果が 0 でなければ
/// 終了、0 なら vtable +0x04 の仮想削除デストラクタへ跳ぶ。
fn release_refcounted(pointee: &mut RefCountedPointee) {
    pointee.ref_count = pointee.ref_count.wrapping_sub(1);
    record_event(GdEvent::RefCountDecremented(pointee.id, pointee.ref_count));
    if pointee.ref_count != 0 {
        return;
    }
    record_event(GdEvent::VirtualDestructor(pointee.id));
}

/// 複合型の静的状態 (リスト部分は解体対象と同形)。
static GD1_COMPOSITE: Mutex<ListObject> = Mutex::new(ListObject { field0: 0, head: None });

/// 複合型クリーンアップ: 先にメンバデストラクタを呼び、次に同じ
/// オブジェクトへリスト解体を適用する。
fn run_composite_cleanup() {
    record_event(GdEvent::MemberDestructor(GD1_COMPOSITE_OBJECT));
    let mut object = GD1_COMPOSITE.lock().unwrap();
    teardown_list_object(&mut object);
}

/// SEAM-GD1-OWNER の投入口: 複合型のリスト部分へノードを追加する。
pub fn gd1_composite_push_node(node_id: u32, node_field0: u32) {
    let mut object = GD1_COMPOSITE.lock().unwrap();
    let mut cursor = &mut object.head;
    while let Some(node) = cursor {
        cursor = &mut node.next;
    }
    *cursor = Some(Box::new(ListNode {
        id: node_id,
        field0: node_field0,
        next: None,
    }));
}

/// メンバ破棄 + 仮想ディスパッチ対象の静的状態: +0x00 にヒープ
/// オブジェクトへのポインタを持つ。
static GD1_MEMBER_VIRTUAL: Mutex<Option<RefCountedPointee>> = Mutex::new(None);

/// メンバ破棄 + 仮想ディスパッチ: 先にメンバデストラクタを呼び、
/// 次に +0x00 のポインタが非 null なら GD-2 と同じ参照カウンタ
/// 解放手順 (減算し、0 で仮想削除デストラクタ) を適用する。
fn run_member_and_virtual_cleanup() {
    record_event(GdEvent::MemberDestructor(GD1_MEMBER_VIRTUAL_OBJECT));
    let mut slot = GD1_MEMBER_VIRTUAL.lock().unwrap();
    if let Some(pointee) = slot.as_mut() {
        release_refcounted(pointee);
    }
}

/// SEAM-GD1-OWNER / SEAM-GD1-DTOR の投入口: +0x00 のポインティを
/// 差し込む。
pub fn gd1_member_virtual_set_pointee(pointee_id: u32, ref_count: i32) {
    *GD1_MEMBER_VIRTUAL.lock().unwrap() = Some(RefCountedPointee {
        id: pointee_id,
        ref_count,
    });
}

/// +0x28 リンクのリストオブジェクト (+0x00 先頭要素)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct OffsetListObject {
    elements: Vec<u32>,
}

static GD1_OFFSET_LIST: Mutex<OffsetListObject> = Mutex::new(OffsetListObject { elements: Vec::new() });

/// +0x28 リスト解体: 要素ごとに (1) 次リンク (+0x28) を先に読む
/// (2) 要素デストラクタを呼ぶ (3) 要素を共有プールへ解放する、
/// を鎖順に行い、最後に +0x00 をゼロ化する (モデルでは要素列を
/// 空にする)。
fn run_offset_list_teardown() {
    let elements = {
        let mut object = GD1_OFFSET_LIST.lock().unwrap();
        std::mem::take(&mut object.elements)
    };
    for element_id in elements {
        record_event(GdEvent::ElementDestructor(element_id));
        pool_free(element_id);
    }
}

/// SEAM-GD1-OWNER の投入口: +0x28 リストへ要素を追加する。
pub fn gd1_offset_list_push_element(element_id: u32) {
    GD1_OFFSET_LIST.lock().unwrap().elements.push(element_id);
}

/// +0x28 リストに残っている要素 ID 列 (鎖順)。
pub fn gd1_offset_list_element_ids() -> Vec<u32> {
    GD1_OFFSET_LIST.lock().unwrap().elements.clone()
}

// ---------------------------------------------------------------------------
// GD-2: インライン ヒープ参照カウンタ解放 + 仮想デストラクタ (17 件)。
// サンクはポインタグローバルを読み、null なら何もせず、そうでなければ
// ポインティの +0x04 を interlocked decrement し、0 になった時だけ
// vtable +0x04 の仮想削除デストラクタへ跳ぶ。ポインタグローバルは
// 全て静的ゼロ (null) で始まる。
// ---------------------------------------------------------------------------

/// GD-2 のポインタグローバル 17 件のアドレス (台帳行順)。
pub const GD2_POINTER_GLOBALS: [u32; 17] = [
    0x0106_dfbc, 0x0106_f8d8, 0x0106_fcfc, 0x0106_fd24, 0x0106_ff08, 0x0106_fe4c, 0x0106_fe50,
    0x0106_fdc0, 0x0106_ff0c, 0x0106_ff94, 0x0106_fec8, 0x0106_fe2c, 0x0106_ff98, 0x0107_010c,
    0x0107_0104, 0x0107_14d0, 0x0107_1564,
];
/// GD-2 の台帳行番号 17 件。
const GD2_LINES: [u32; 17] = [
    256, 319, 320, 321, 362, 365, 366, 367, 368, 373, 374, 375, 376, 382, 383, 601, 615,
];

/// GD-2 のポインタスロット 17 件の静的状態 (全て null で開始)。
static GD2_POINTERS: Mutex<[Option<RefCountedPointee>; 17]> = Mutex::new([None; 17]);

fn run_refcount_release(index: usize) {
    let mut pointers = GD2_POINTERS.lock().unwrap();
    if let Some(pointee) = pointers[index].as_mut() {
        release_refcounted(pointee);
    }
}

/// SEAM-GD2-POINTEE の投入口: ポインタスロットへポインティを
/// 差し込む。
pub fn gd2_set_pointee(index: usize, pointee_id: u32, ref_count: i32) {
    GD2_POINTERS.lock().unwrap()[index] = Some(RefCountedPointee {
        id: pointee_id,
        ref_count,
    });
}

/// ポインタスロットのポインティ参照カウンタ (null なら None)。
pub fn gd2_pointee_ref_count(index: usize) -> Option<i32> {
    GD2_POINTERS.lock().unwrap()[index].map(|pointee| pointee.ref_count)
}

// ---------------------------------------------------------------------------
// GD-3: インライン本体 (6 件)。
// ---------------------------------------------------------------------------

/// GD-3 文字列解放対象 4 件のオブジェクトアドレス (台帳行順)。
/// レイアウト: +0x00 バッファポインタ、+0x04 / +0x06 ワード。
pub const GD3_STRING_OBJECTS: [u32; 4] = [0x0106_dcf8, 0x0107_2344, 0x0107_2544, 0x0107_255c];
/// GD-3 文字列解放対象 4 件の台帳行番号。
const GD3_STRING_LINES: [u32; 4] = [244, 665, 681, 682];

/// 特殊文字列オブジェクトのアドレス。レイアウト: +0x00 vtable、
/// +0x04 バッファポインタ、+0x08 / +0x0c ワード。
pub const GD3_SPECIAL_OBJECT: u32 = 0x00f4_bf78;
/// 特殊文字列オブジェクトの基底 vtable 値 (クリーンアップが
/// 無条件で書き戻す)。
pub const GD3_SPECIAL_BASE_VTABLE: u32 = 0x00db_f320;

/// 文字列オブジェクト (+0x00 バッファ、+0x04 / +0x06 ワード)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StringObject {
    buffer: Option<u32>,
    word_plus4: u16,
    word_plus6: u16,
}

/// GD-3 文字列オブジェクト 4 件の静的状態 (全てゼロ初期化)。
static GD3_STRINGS: Mutex<[StringObject; 4]> =
    Mutex::new([const { StringObject { buffer: None, word_plus4: 0, word_plus6: 0 } }; 4]);

/// 文字列解放: バッファ (+0x00) が非 null なら共有プールへ解放し、
/// 次に +0x00、+0x06、+0x04 の順でゼロ化する (ゼロ化はバッファの
/// 有無によらず常に行われる)。
fn run_string_free(index: usize) {
    let object_address = GD3_STRING_OBJECTS[index];
    let mut strings = GD3_STRINGS.lock().unwrap();
    let object = &mut strings[index];
    if let Some(buffer_id) = object.buffer.take() {
        record_event(GdEvent::StringBufferFreed(object_address));
        pool_free(buffer_id);
    }
    object.word_plus6 = 0;
    record_event(GdEvent::StringWordCleared(object_address, 6));
    object.word_plus4 = 0;
    record_event(GdEvent::StringWordCleared(object_address, 4));
}

/// SEAM-GD1-OWNER と同種の投入口: 文字列オブジェクトへバッファと
/// ワードを差し込む。
pub fn gd3_string_set(index: usize, buffer: Option<u32>, word_plus4: u16, word_plus6: u16) {
    GD3_STRINGS.lock().unwrap()[index] = StringObject {
        buffer,
        word_plus4,
        word_plus6,
    };
}

/// 文字列オブジェクトの現在値 (バッファ, +0x04 ワード, +0x06 ワード)。
pub fn gd3_string_state(index: usize) -> (Option<u32>, u16, u16) {
    let strings = GD3_STRINGS.lock().unwrap();
    (
        strings[index].buffer,
        strings[index].word_plus4,
        strings[index].word_plus6,
    )
}

/// 特殊文字列オブジェクト (+0x00 vtable、+0x04 バッファ、
/// +0x08 / +0x0c ワード)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SpecialStringObject {
    vtable: u32,
    buffer: Option<u32>,
    word_plus8: u32,
    word_plus12: u32,
}

static GD3_SPECIAL: Mutex<SpecialStringObject> = Mutex::new(SpecialStringObject {
    vtable: GD3_SPECIAL_BASE_VTABLE,
    buffer: None,
    word_plus8: 0,
    word_plus12: 0,
});

/// 特殊文字列クリーンアップ: バッファ (+0x04) を先に読み、次に
/// vtable (+0x00) へ基底 vtable を無条件で書き戻す。バッファが
/// null ならそこで終わる (ワードのゼロ化は走らない)。非 null
/// ならメンバ解放関数を呼び、+0x04、+0x0c、+0x08 の順でゼロ化
/// する。
fn run_special_string_cleanup() {
    let mut object = GD3_SPECIAL.lock().unwrap();
    let buffer = object.buffer;
    object.vtable = GD3_SPECIAL_BASE_VTABLE;
    record_event(GdEvent::VtableReset(GD3_SPECIAL_OBJECT));
    if buffer.is_none() {
        return;
    }
    record_event(GdEvent::MemberBufferReleased(GD3_SPECIAL_OBJECT));
    object.buffer = None;
    record_event(GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 4));
    object.word_plus12 = 0;
    record_event(GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 12));
    object.word_plus8 = 0;
    record_event(GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 8));
}

/// 投入口: 特殊文字列オブジェクトの全フィールドを差し込む。
pub fn gd3_special_set(vtable: u32, buffer: Option<u32>, word_plus8: u32, word_plus12: u32) {
    *GD3_SPECIAL.lock().unwrap() = SpecialStringObject {
        vtable,
        buffer,
        word_plus8,
        word_plus12,
    };
}

/// 特殊文字列オブジェクトの現在値 (vtable, バッファ, +0x08, +0x0c)。
pub fn gd3_special_state() -> (u32, Option<u32>, u32, u32) {
    let object = GD3_SPECIAL.lock().unwrap();
    (object.vtable, object.buffer, object.word_plus8, object.word_plus12)
}

// ---------------------------------------------------------------------------
// 初期化関数 44 件: 各行の本体は「自分のサンクを終了時登録ラッパーへ
// 渡す」だけであり、ここでは対応するクリーンアップを登録表へ
// 1 件ずつ積む。
// ---------------------------------------------------------------------------

/// リスト解体クリーンアップ (台帳 258 行) の登録。
pub fn initialize_exit_cleanup_line_258() {
    register_gd_cleanup(GdCleanup::ListTeardown(0));
}
/// リスト解体クリーンアップ (台帳 259 行) の登録。
pub fn initialize_exit_cleanup_line_259() {
    register_gd_cleanup(GdCleanup::ListTeardown(1));
}
/// リスト解体クリーンアップ (台帳 260 行) の登録。
pub fn initialize_exit_cleanup_line_260() {
    register_gd_cleanup(GdCleanup::ListTeardown(2));
}
/// リスト解体クリーンアップ (台帳 379 行) の登録。
pub fn initialize_exit_cleanup_line_379() {
    register_gd_cleanup(GdCleanup::ListTeardown(3));
}
/// リスト解体クリーンアップ (台帳 388 行) の登録。
pub fn initialize_exit_cleanup_line_388() {
    register_gd_cleanup(GdCleanup::ListTeardown(4));
}
/// リスト解体クリーンアップ (台帳 612 行) の登録。
pub fn initialize_exit_cleanup_line_612() {
    register_gd_cleanup(GdCleanup::ListTeardown(5));
}
/// リスト解体クリーンアップ (台帳 613 行) の登録。
pub fn initialize_exit_cleanup_line_613() {
    register_gd_cleanup(GdCleanup::ListTeardown(6));
}
/// リスト解体クリーンアップ (台帳 632 行) の登録。
pub fn initialize_exit_cleanup_line_632() {
    register_gd_cleanup(GdCleanup::ListTeardown(7));
}
/// リスト解体クリーンアップ (台帳 633 行) の登録。
pub fn initialize_exit_cleanup_line_633() {
    register_gd_cleanup(GdCleanup::ListTeardown(8));
}
/// リスト解体クリーンアップ (台帳 634 行) の登録。
pub fn initialize_exit_cleanup_line_634() {
    register_gd_cleanup(GdCleanup::ListTeardown(9));
}
/// リスト解体クリーンアップ (台帳 635 行) の登録。
pub fn initialize_exit_cleanup_line_635() {
    register_gd_cleanup(GdCleanup::ListTeardown(10));
}
/// リスト解体クリーンアップ (台帳 658 行) の登録。
pub fn initialize_exit_cleanup_line_658() {
    register_gd_cleanup(GdCleanup::ListTeardown(11));
}
/// リスト解体クリーンアップ (台帳 698 行) の登録。
pub fn initialize_exit_cleanup_line_698() {
    register_gd_cleanup(GdCleanup::ListTeardown(12));
}
/// コンテナ一括クリアクリーンアップ (台帳 369 行) の登録。
pub fn initialize_exit_cleanup_line_369() {
    register_gd_cleanup(GdCleanup::ContainerClear(0));
}
/// コンテナ一括クリアクリーンアップ (台帳 370 行) の登録。
pub fn initialize_exit_cleanup_line_370() {
    register_gd_cleanup(GdCleanup::ContainerClear(1));
}
/// コンテナ一括クリアクリーンアップ (台帳 371 行) の登録。
pub fn initialize_exit_cleanup_line_371() {
    register_gd_cleanup(GdCleanup::ContainerClear(2));
}
/// コンテナ一括クリアクリーンアップ (台帳 372 行) の登録。
pub fn initialize_exit_cleanup_line_372() {
    register_gd_cleanup(GdCleanup::ContainerClear(3));
}
/// コンテナ一括クリアクリーンアップ (台帳 377 行) の登録。
pub fn initialize_exit_cleanup_line_377() {
    register_gd_cleanup(GdCleanup::ContainerClear(4));
}
/// 複合型クリーンアップ (台帳 25 行) の登録。
pub fn initialize_exit_cleanup_line_25() {
    register_gd_cleanup(GdCleanup::Composite);
}

/// メンバ破棄 + 仮想ディスパッチクリーンアップ (台帳 614 行) の登録。
pub fn initialize_exit_cleanup_line_614() {
    register_gd_cleanup(GdCleanup::MemberAndVirtual);
}

/// +0x28 リスト解体クリーンアップ (台帳 690 行) の登録。
pub fn initialize_exit_cleanup_line_690() {
    register_gd_cleanup(GdCleanup::OffsetListTeardown);
}

/// 参照カウンタ解放クリーンアップ (台帳 256 行) の登録。
pub fn initialize_exit_cleanup_line_256() {
    register_gd_cleanup(GdCleanup::RefCountRelease(0));
}
/// 参照カウンタ解放クリーンアップ (台帳 319 行) の登録。
pub fn initialize_exit_cleanup_line_319() {
    register_gd_cleanup(GdCleanup::RefCountRelease(1));
}
/// 参照カウンタ解放クリーンアップ (台帳 320 行) の登録。
pub fn initialize_exit_cleanup_line_320() {
    register_gd_cleanup(GdCleanup::RefCountRelease(2));
}
/// 参照カウンタ解放クリーンアップ (台帳 321 行) の登録。
pub fn initialize_exit_cleanup_line_321() {
    register_gd_cleanup(GdCleanup::RefCountRelease(3));
}
/// 参照カウンタ解放クリーンアップ (台帳 362 行) の登録。
pub fn initialize_exit_cleanup_line_362() {
    register_gd_cleanup(GdCleanup::RefCountRelease(4));
}
/// 参照カウンタ解放クリーンアップ (台帳 365 行) の登録。
pub fn initialize_exit_cleanup_line_365() {
    register_gd_cleanup(GdCleanup::RefCountRelease(5));
}
/// 参照カウンタ解放クリーンアップ (台帳 366 行) の登録。
pub fn initialize_exit_cleanup_line_366() {
    register_gd_cleanup(GdCleanup::RefCountRelease(6));
}
/// 参照カウンタ解放クリーンアップ (台帳 367 行) の登録。
pub fn initialize_exit_cleanup_line_367() {
    register_gd_cleanup(GdCleanup::RefCountRelease(7));
}
/// 参照カウンタ解放クリーンアップ (台帳 368 行) の登録。
pub fn initialize_exit_cleanup_line_368() {
    register_gd_cleanup(GdCleanup::RefCountRelease(8));
}
/// 参照カウンタ解放クリーンアップ (台帳 373 行) の登録。
pub fn initialize_exit_cleanup_line_373() {
    register_gd_cleanup(GdCleanup::RefCountRelease(9));
}
/// 参照カウンタ解放クリーンアップ (台帳 374 行) の登録。
pub fn initialize_exit_cleanup_line_374() {
    register_gd_cleanup(GdCleanup::RefCountRelease(10));
}
/// 参照カウンタ解放クリーンアップ (台帳 375 行) の登録。
pub fn initialize_exit_cleanup_line_375() {
    register_gd_cleanup(GdCleanup::RefCountRelease(11));
}
/// 参照カウンタ解放クリーンアップ (台帳 376 行) の登録。
pub fn initialize_exit_cleanup_line_376() {
    register_gd_cleanup(GdCleanup::RefCountRelease(12));
}
/// 参照カウンタ解放クリーンアップ (台帳 382 行) の登録。
pub fn initialize_exit_cleanup_line_382() {
    register_gd_cleanup(GdCleanup::RefCountRelease(13));
}
/// 参照カウンタ解放クリーンアップ (台帳 383 行) の登録。
pub fn initialize_exit_cleanup_line_383() {
    register_gd_cleanup(GdCleanup::RefCountRelease(14));
}
/// 参照カウンタ解放クリーンアップ (台帳 601 行) の登録。
pub fn initialize_exit_cleanup_line_601() {
    register_gd_cleanup(GdCleanup::RefCountRelease(15));
}
/// 参照カウンタ解放クリーンアップ (台帳 615 行) の登録。
pub fn initialize_exit_cleanup_line_615() {
    register_gd_cleanup(GdCleanup::RefCountRelease(16));
}
/// 文字列解放クリーンアップ (台帳 244 行) の登録。
pub fn initialize_exit_cleanup_line_244() {
    register_gd_cleanup(GdCleanup::StringFree(0));
}
/// 文字列解放クリーンアップ (台帳 665 行) の登録。
pub fn initialize_exit_cleanup_line_665() {
    register_gd_cleanup(GdCleanup::StringFree(1));
}
/// 文字列解放クリーンアップ (台帳 681 行) の登録。
pub fn initialize_exit_cleanup_line_681() {
    register_gd_cleanup(GdCleanup::StringFree(2));
}
/// 文字列解放クリーンアップ (台帳 682 行) の登録。
pub fn initialize_exit_cleanup_line_682() {
    register_gd_cleanup(GdCleanup::StringFree(3));
}
/// 特殊文字列クリーンアップ (台帳 261 行) の登録。
pub fn initialize_exit_cleanup_line_261() {
    register_gd_cleanup(GdCleanup::SpecialString);
}

/// 空サンククリーンアップ (台帳 628 行) の登録。
pub fn initialize_exit_cleanup_line_628() {
    register_gd_cleanup(GdCleanup::Empty);
}

/// GD-1 の 21 件を台帳行順に登録する。
pub fn initialize_gd1_exit_cleanups() {
    initialize_exit_cleanup_line_25();
    initialize_exit_cleanup_line_258();
    initialize_exit_cleanup_line_259();
    initialize_exit_cleanup_line_260();
    initialize_exit_cleanup_line_369();
    initialize_exit_cleanup_line_370();
    initialize_exit_cleanup_line_371();
    initialize_exit_cleanup_line_372();
    initialize_exit_cleanup_line_377();
    initialize_exit_cleanup_line_379();
    initialize_exit_cleanup_line_388();
    initialize_exit_cleanup_line_612();
    initialize_exit_cleanup_line_613();
    initialize_exit_cleanup_line_614();
    initialize_exit_cleanup_line_632();
    initialize_exit_cleanup_line_633();
    initialize_exit_cleanup_line_634();
    initialize_exit_cleanup_line_635();
    initialize_exit_cleanup_line_658();
    initialize_exit_cleanup_line_690();
    initialize_exit_cleanup_line_698();
}

/// GD-2 の 17 件を台帳行順に登録する。
pub fn initialize_gd2_exit_cleanups() {
    initialize_exit_cleanup_line_256();
    initialize_exit_cleanup_line_319();
    initialize_exit_cleanup_line_320();
    initialize_exit_cleanup_line_321();
    initialize_exit_cleanup_line_362();
    initialize_exit_cleanup_line_365();
    initialize_exit_cleanup_line_366();
    initialize_exit_cleanup_line_367();
    initialize_exit_cleanup_line_368();
    initialize_exit_cleanup_line_373();
    initialize_exit_cleanup_line_374();
    initialize_exit_cleanup_line_375();
    initialize_exit_cleanup_line_376();
    initialize_exit_cleanup_line_382();
    initialize_exit_cleanup_line_383();
    initialize_exit_cleanup_line_601();
    initialize_exit_cleanup_line_615();
}

/// GD-3 の 6 件を台帳行順に登録する。
pub fn initialize_gd3_exit_cleanups() {
    initialize_exit_cleanup_line_244();
    initialize_exit_cleanup_line_261();
    initialize_exit_cleanup_line_628();
    initialize_exit_cleanup_line_665();
    initialize_exit_cleanup_line_681();
    initialize_exit_cleanup_line_682();
}

/// 全 44 件を台帳行順に登録する。
pub fn initialize_all_gd_exit_cleanups() {
    initialize_exit_cleanup_line_25();
    initialize_exit_cleanup_line_244();
    initialize_exit_cleanup_line_256();
    initialize_exit_cleanup_line_258();
    initialize_exit_cleanup_line_259();
    initialize_exit_cleanup_line_260();
    initialize_exit_cleanup_line_261();
    initialize_exit_cleanup_line_319();
    initialize_exit_cleanup_line_320();
    initialize_exit_cleanup_line_321();
    initialize_exit_cleanup_line_362();
    initialize_exit_cleanup_line_365();
    initialize_exit_cleanup_line_366();
    initialize_exit_cleanup_line_367();
    initialize_exit_cleanup_line_368();
    initialize_exit_cleanup_line_369();
    initialize_exit_cleanup_line_370();
    initialize_exit_cleanup_line_371();
    initialize_exit_cleanup_line_372();
    initialize_exit_cleanup_line_373();
    initialize_exit_cleanup_line_374();
    initialize_exit_cleanup_line_375();
    initialize_exit_cleanup_line_376();
    initialize_exit_cleanup_line_377();
    initialize_exit_cleanup_line_379();
    initialize_exit_cleanup_line_382();
    initialize_exit_cleanup_line_383();
    initialize_exit_cleanup_line_388();
    initialize_exit_cleanup_line_601();
    initialize_exit_cleanup_line_612();
    initialize_exit_cleanup_line_613();
    initialize_exit_cleanup_line_614();
    initialize_exit_cleanup_line_615();
    initialize_exit_cleanup_line_628();
    initialize_exit_cleanup_line_632();
    initialize_exit_cleanup_line_633();
    initialize_exit_cleanup_line_634();
    initialize_exit_cleanup_line_635();
    initialize_exit_cleanup_line_658();
    initialize_exit_cleanup_line_665();
    initialize_exit_cleanup_line_681();
    initialize_exit_cleanup_line_682();
    initialize_exit_cleanup_line_690();
    initialize_exit_cleanup_line_698();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト同士の干渉を避けるための直列化ロック。
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    /// 全モデル状態を静的初期化状態へ戻す。
    fn reset_gd_state() {
        GD_EXIT_CLEANUPS.lock().unwrap().clear();
        clear_gd_event_log();
        *GD1_LISTS.lock().unwrap() = [const { ListObject { field0: 0, head: None } }; 13];
        *GD1_CONTAINERS.lock().unwrap() =
            [const { ContainerObject { field0: 0, field4: 0, field8: 0, elements: Vec::new() } }; 5];
        *SHARED_FREE_LIST.lock().unwrap() = SharedFreeList { stack: Vec::new(), count: 0 };
        *GD1_COMPOSITE.lock().unwrap() = ListObject { field0: 0, head: None };
        *GD1_MEMBER_VIRTUAL.lock().unwrap() = None;
        *GD1_OFFSET_LIST.lock().unwrap() = OffsetListObject { elements: Vec::new() };
        *GD2_POINTERS.lock().unwrap() = [None; 17];
        *GD3_STRINGS.lock().unwrap() =
            [const { StringObject { buffer: None, word_plus4: 0, word_plus6: 0 } }; 4];
        *GD3_SPECIAL.lock().unwrap() = SpecialStringObject {
            vtable: GD3_SPECIAL_BASE_VTABLE,
            buffer: None,
            word_plus8: 0,
            word_plus12: 0,
        };
    }

    /// CleanupRan を除いたイベント列。
    fn action_events() -> Vec<GdEvent> {
        gd_event_log()
            .into_iter()
            .filter(|event| !matches!(event, GdEvent::CleanupRan(_)))
            .collect()
    }

    #[test]
    fn gd1_list_teardown_populated_chain_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd1_list_set_field0(0, 0xaaaa);
        gd1_list_push_node(0, 101, 0x1111);
        gd1_list_push_node(0, 102, 0x2222);
        gd1_list_push_node(0, 103, 0x3333);
        initialize_exit_cleanup_line_258();
        run_gd_exit_cleanups();
        // 鎖順に「+0x00 ゼロ化 → プール解放」が進む。
        assert_eq!(
            action_events(),
            vec![
                GdEvent::ListNodeFieldCleared(101),
                GdEvent::PoolFree(101),
                GdEvent::ListNodeFieldCleared(102),
                GdEvent::PoolFree(102),
                GdEvent::ListNodeFieldCleared(103),
                GdEvent::PoolFree(103),
            ]
        );
        assert_eq!(gd1_list_node_ids(0), Vec::<u32>::new());
        assert_eq!(gd1_list_field0(0), 0);
    }

    #[test]
    fn gd1_list_teardown_zero_state_all_thirteen() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        for index in 0..13 {
            gd1_list_set_field0(index, 0x5000 + index as u32);
        }
        for line in [258, 259, 260, 379, 388, 612, 613, 632, 633, 634, 635, 658, 698] {
            match line {
                258 => initialize_exit_cleanup_line_258(),
                259 => initialize_exit_cleanup_line_259(),
                260 => initialize_exit_cleanup_line_260(),
                379 => initialize_exit_cleanup_line_379(),
                388 => initialize_exit_cleanup_line_388(),
                612 => initialize_exit_cleanup_line_612(),
                613 => initialize_exit_cleanup_line_613(),
                632 => initialize_exit_cleanup_line_632(),
                633 => initialize_exit_cleanup_line_633(),
                634 => initialize_exit_cleanup_line_634(),
                635 => initialize_exit_cleanup_line_635(),
                658 => initialize_exit_cleanup_line_658(),
                _ => initialize_exit_cleanup_line_698(),
            }
        }
        run_gd_exit_cleanups();
        // 空の鎖では解放は起きず、+0x00 のゼロ化だけが全件に走る。
        assert_eq!(action_events(), Vec::<GdEvent>::new());
        for index in 0..13 {
            assert_eq!(gd1_list_field0(index), 0);
        }
    }

    #[test]
    fn gd1_container_clear_populated_with_flush() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd1_container_set_fields(0, 0xaaaa, 0xbbbb, 0xcccc);
        gd1_container_push_element(0, 201, 0x11, 0x22);
        gd1_container_push_element(0, 202, 0x33, 0x44);
        gd1_container_push_element(0, 203, 0x55, 0x66);
        gd_set_shared_free_list_count(3);
        initialize_exit_cleanup_line_369();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::ContainerElementRemoved(201),
                GdEvent::ContainerElementRecycled(201),
                GdEvent::ContainerElementRemoved(202),
                GdEvent::ContainerElementRecycled(202),
                GdEvent::ContainerElementRemoved(203),
                GdEvent::ContainerElementRecycled(203),
                GdEvent::SharedSetFlushed,
            ]
        );
        assert_eq!(gd_shared_free_list_stack(), vec![201, 202, 203]);
        assert_eq!(gd_shared_free_list_count(), 0);
        assert_eq!(gd1_container_element_ids(0), Vec::<u32>::new());
        assert_eq!(gd1_container_fields(0), (0, 0, 0));
    }

    #[test]
    fn gd1_container_clear_no_flush_above_zero_and_empty() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        // 残数が 0 に届かなければフラッシュは走らない。
        gd1_container_push_element(1, 211, 0x11, 0x22);
        gd_set_shared_free_list_count(5);
        initialize_exit_cleanup_line_370();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::ContainerElementRemoved(211),
                GdEvent::ContainerElementRecycled(211),
            ]
        );
        assert_eq!(gd_shared_free_list_count(), 4);
        // 空のコンテナでは要素イベント無しでフィールドだけゼロ化。
        reset_gd_state();
        gd1_container_set_fields(2, 0xaaaa, 0xbbbb, 0xcccc);
        initialize_exit_cleanup_line_371();
        run_gd_exit_cleanups();
        assert_eq!(action_events(), Vec::<GdEvent>::new());
        assert_eq!(gd1_container_fields(2), (0, 0, 0));
    }

    #[test]
    fn gd1_composite_member_destructor_then_list() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd1_composite_push_node(301, 0x1111);
        gd1_composite_push_node(302, 0x2222);
        initialize_exit_cleanup_line_25();
        run_gd_exit_cleanups();
        // メンバ破棄が先、リスト解体が後。
        assert_eq!(
            action_events(),
            vec![
                GdEvent::MemberDestructor(GD1_COMPOSITE_OBJECT),
                GdEvent::ListNodeFieldCleared(301),
                GdEvent::PoolFree(301),
                GdEvent::ListNodeFieldCleared(302),
                GdEvent::PoolFree(302),
            ]
        );
    }

    #[test]
    fn gd1_member_virtual_and_offset_list() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        // 参照カウンタ 1: メンバ破棄 → 減算 → 仮想デストラクタ。
        gd1_member_virtual_set_pointee(401, 1);
        initialize_exit_cleanup_line_614();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::MemberDestructor(GD1_MEMBER_VIRTUAL_OBJECT),
                GdEvent::RefCountDecremented(401, 0),
                GdEvent::VirtualDestructor(401),
            ]
        );
        // 参照カウンタ 2: 仮想デストラクタは走らない。
        reset_gd_state();
        gd1_member_virtual_set_pointee(402, 2);
        initialize_exit_cleanup_line_614();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::MemberDestructor(GD1_MEMBER_VIRTUAL_OBJECT),
                GdEvent::RefCountDecremented(402, 1),
            ]
        );
        // ポインタ null: メンバ破棄のみ。
        reset_gd_state();
        initialize_exit_cleanup_line_614();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![GdEvent::MemberDestructor(GD1_MEMBER_VIRTUAL_OBJECT)]
        );
        // +0x28 リスト: 要素デストラクタ → プール解放を鎖順に。
        reset_gd_state();
        gd1_offset_list_push_element(501);
        gd1_offset_list_push_element(502);
        initialize_exit_cleanup_line_690();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::ElementDestructor(501),
                GdEvent::PoolFree(501),
                GdEvent::ElementDestructor(502),
                GdEvent::PoolFree(502),
            ]
        );
        assert_eq!(gd1_offset_list_element_ids(), Vec::<u32>::new());
    }

    #[test]
    fn gd1_registration_census_and_lifo_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        initialize_gd1_exit_cleanups();
        assert_eq!(gd_registered_cleanup_count(), 21);
        assert_eq!(
            gd_registered_cleanup_lines(),
            vec![
                25, 258, 259, 260, 369, 370, 371, 372, 377, 379, 388, 612, 613, 614, 632, 633,
                634, 635, 658, 690, 698,
            ]
        );
        run_gd_exit_cleanups();
        let ran: Vec<u32> = gd_event_log()
            .into_iter()
            .filter_map(|event| match event {
                GdEvent::CleanupRan(line) => Some(line),
                _ => None,
            })
            .collect();
        // 実行は登録の逆順 (LIFO)。
        assert_eq!(
            ran,
            vec![
                698, 690, 658, 635, 634, 633, 632, 614, 613, 612, 388, 379, 377, 372, 371, 370,
                369, 260, 259, 258, 25,
            ]
        );
        assert_eq!(gd_registered_cleanup_count(), 0);
    }

    #[test]
    fn gd2_null_slots_do_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        initialize_gd2_exit_cleanups();
        assert_eq!(gd_registered_cleanup_count(), 17);
        run_gd_exit_cleanups();
        assert_eq!(action_events(), Vec::<GdEvent>::new());
        for index in 0..17 {
            assert_eq!(gd2_pointee_ref_count(index), None);
        }
    }

    #[test]
    fn gd2_decrement_to_nonzero_keeps_pointee() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd2_set_pointee(0, 601, 3);
        initialize_exit_cleanup_line_256();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![GdEvent::RefCountDecremented(601, 2)]
        );
        assert_eq!(gd2_pointee_ref_count(0), Some(2));
    }

    #[test]
    fn gd2_decrement_to_zero_dispatches_virtual_destructor() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd2_set_pointee(16, 602, 1);
        initialize_exit_cleanup_line_615();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::RefCountDecremented(602, 0),
                GdEvent::VirtualDestructor(602),
            ]
        );
        assert_eq!(gd2_pointee_ref_count(16), Some(0));
    }

    #[test]
    fn gd3_string_free_populated_and_empty() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd3_string_set(0, Some(701), 0x1234, 0x5678);
        initialize_exit_cleanup_line_244();
        run_gd_exit_cleanups();
        // 解放の後、+0x06、+0x04 の順でワードをゼロ化する。
        assert_eq!(
            action_events(),
            vec![
                GdEvent::StringBufferFreed(GD3_STRING_OBJECTS[0]),
                GdEvent::PoolFree(701),
                GdEvent::StringWordCleared(GD3_STRING_OBJECTS[0], 6),
                GdEvent::StringWordCleared(GD3_STRING_OBJECTS[0], 4),
            ]
        );
        assert_eq!(gd3_string_state(0), (None, 0, 0));
        // バッファ無しでもワードのゼロ化は常に行われる。
        reset_gd_state();
        gd3_string_set(1, None, 0x1234, 0x5678);
        initialize_exit_cleanup_line_665();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![
                GdEvent::StringWordCleared(GD3_STRING_OBJECTS[1], 6),
                GdEvent::StringWordCleared(GD3_STRING_OBJECTS[1], 4),
            ]
        );
        assert_eq!(gd3_string_state(1), (None, 0, 0));
    }

    #[test]
    fn gd3_special_vtable_reset_and_conditional_zeroing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        gd3_special_set(0xdead_beef, Some(801), 0x1111_2222, 0x3333_4444);
        initialize_exit_cleanup_line_261();
        run_gd_exit_cleanups();
        // vtable 書き戻しが先、解放の後 +0x04、+0x0c、+0x08 の順で
        // ゼロ化する。
        assert_eq!(
            action_events(),
            vec![
                GdEvent::VtableReset(GD3_SPECIAL_OBJECT),
                GdEvent::MemberBufferReleased(GD3_SPECIAL_OBJECT),
                GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 4),
                GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 12),
                GdEvent::SpecialWordCleared(GD3_SPECIAL_OBJECT, 8),
            ]
        );
        assert_eq!(
            gd3_special_state(),
            (GD3_SPECIAL_BASE_VTABLE, None, 0, 0)
        );
        // バッファ null: vtable 書き戻しだけが走り、ワードは残る。
        reset_gd_state();
        gd3_special_set(0xdead_beef, None, 0x1111_2222, 0x3333_4444);
        initialize_exit_cleanup_line_261();
        run_gd_exit_cleanups();
        assert_eq!(
            action_events(),
            vec![GdEvent::VtableReset(GD3_SPECIAL_OBJECT)]
        );
        assert_eq!(
            gd3_special_state(),
            (GD3_SPECIAL_BASE_VTABLE, None, 0x1111_2222, 0x3333_4444)
        );
    }

    #[test]
    fn gd3_empty_thunk_registers_and_does_nothing() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        initialize_exit_cleanup_line_628();
        assert_eq!(gd_registered_cleanup_lines(), vec![628]);
        run_gd_exit_cleanups();
        assert_eq!(action_events(), Vec::<GdEvent>::new());
        assert_eq!(gd_registered_cleanup_count(), 0);
    }

    #[test]
    fn gd_all_forty_four_registration_census() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset_gd_state();
        initialize_all_gd_exit_cleanups();
        assert_eq!(gd_registered_cleanup_count(), 44);
        assert_eq!(
            gd_registered_cleanup_lines(),
            vec![
                25, 244, 256, 258, 259, 260, 261, 319, 320, 321, 362, 365, 366, 367, 368, 369,
                370, 371, 372, 373, 374, 375, 376, 377, 379, 382, 383, 388, 601, 612, 613, 614,
                615, 628, 632, 633, 634, 635, 658, 665, 681, 682, 690, 698,
            ]
        );
        run_gd_exit_cleanups();
        let ran: Vec<u32> = gd_event_log()
            .into_iter()
            .filter_map(|event| match event {
                GdEvent::CleanupRan(line) => Some(line),
                _ => None,
            })
            .collect();
        assert_eq!(ran.len(), 44);
        assert_eq!(ran[0], 698);
        assert_eq!(ran[43], 25);
        // 全て静的初期化状態のため、作用イベントは無条件に走る
        // メンバ破棄呼び出し・特殊文字列の vtable 書き戻し・文字列
        // ワードのゼロ化だけ。
        assert!(action_events()
            .iter()
            .all(|event| matches!(
                event,
                GdEvent::MemberDestructor(_)
                    | GdEvent::VtableReset(_)
                    | GdEvent::StringWordCleared(_, _)
            )));
    }
}
