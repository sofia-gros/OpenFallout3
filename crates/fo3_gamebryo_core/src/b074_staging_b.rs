//! ステージングブロック後半の下書き群（制約複製・グラフ収集・呼び出しディスパッチ・物理系初期化など）。

/// 制約種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintKind {
    /// 制限付きヒンジ。
    LimitedHinge,
    /// ラグドール。
    Ragdoll,
    /// その他（変換不可）。
    Other,
}

///  powered 制約生成のシーム（データ複製・モーター接続・実体制御は後段）。
pub trait PoweredConstraintSeam {
    /// ヒンジ用データを作りモーターを設定し有効化フラグを適用する一連の呼び出し。
    fn build_hinge(&mut self, enable_motors: bool);
    /// ラグドール用データを作りモーターを 3 経路で設定しフラグ適用する一連の呼び出し。
    fn build_ragdoll(&mut self, enable_motors: bool);
    /// エラー報告（重要度, タグ, メッセージ, ファイル名, 行番号）。
    fn report(&mut self, level: i32, tag: u32, message: &str, file: &str, line: i32);
}

/// 制約の複製結果モデル。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintClone {
    /// 元の名前。
    pub name: String,
    /// 元の優先度。
    pub priority: i32,
}

/// 制約を powered 化して複製する。ヒンジ／ラグドール以外は 2 件のエラーを報告して None を返す（部分着地：データ実体はシーム）。
pub fn create_powered_constraint<S: PoweredConstraintSeam>(
    seam: &mut S,
    kind: ConstraintKind,
    name: &str,
    priority: i32,
    enable_motors: bool,
) -> Option<ConstraintClone> {
    match kind {
        ConstraintKind::LimitedHinge => {
            seam.build_hinge(enable_motors);
            Some(ConstraintClone { name: name.to_string(), priority })
        }
        ConstraintKind::Ragdoll => {
            seam.build_ragdoll(enable_motors);
            Some(ConstraintClone { name: name.to_string(), priority })
        }
        ConstraintKind::Other => {
            let msg1 = format!("Cannot convert constraint \"{}\" to a powered constraint.", name);
            seam.report(1, 0xabba_1b34, &msg1, ".\\Constraint\\Bilateral\\hkpConstraintUtils.cpp", 87);
            seam.report(1, 0xabba_1b34, "Only limited hinges and ragdoll constraints can be powered.", ".\\Constraint\\Bilateral\\hkpConstraintUtils.cpp", 88);
            None
        }
    }
}

/// 容量フラグ付き配列（要素数と容量フラグを分離して持つモデル）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChainArrayModel {
    /// 要素群。
    pub data: Vec<usize>,
    /// 容量フラグ（下位 30 ビットが容量）。
    pub cap_flags: u32,
}

impl ChainArrayModel {
    /// 満杯（要素数 == 容量）なら grow コールバックで 4 増やし、末尾へ追加する。
    pub fn push_growing(&mut self, value: usize, grow: &mut dyn FnMut(&mut ChainArrayModel, i32)) {
        if self.data.len() as u32 == (self.cap_flags & 0x3fff_ffff) {
            grow(self, 4);
        }
        self.data.push(value);
    }
}

/// グラフ要素（2 つのリンク先識別子）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainElem {
    /// リンク 0x14。
    pub link14: usize,
    /// リンク 0x18。
    pub link18: usize,
}

/// ノードに接続する要素を走査し、相手端点を out_nodes へ、要素識別子を out_edges へ集める。
pub fn collect_connected_nodes_and_edges(
    src: &[ChainElem],
    node: usize,
    out_nodes: &mut ChainArrayModel,
    out_edges: &mut ChainArrayModel,
    grow: &mut dyn FnMut(&mut ChainArrayModel, i32),
) {
    for (i, elem) in src.iter().enumerate() {
        let a = elem.link14;
        if a == node || elem.link18 == node {
            let other = elem.link18 ^ a ^ node;
            out_nodes.push_growing(other, grow);
            out_edges.push_growing(i, grow);
        }
    }
}

/// ディスパッチ先オブジェクトのシーム。
pub trait DispatchSeam {
    /// ローカルオブジェクトへ (ゼロ埋め 2 int バッファ, 対象フィールド値) で呼び出す。
    fn dispatch(&mut self, buffer: [i32; 2], target: i32);
}

/// value をローカルへ格納し、ゼロ埋めバッファと対象のオフセット 0x20 フィールドでディスパッチする（部分着地：実呼び出しはシーム）。
pub fn dispatch_value<S: DispatchSeam>(seam: &mut S, object_target_field: i32, value: i32) {
    let local_value = value;
    let buffer = [0i32, 0i32];
    let _ = local_value;
    seam.dispatch(buffer, object_target_field);
}

/// 引数付き仮想呼び出しを持つアイテムのシーム。
pub trait ItemWithArg {
    /// 引数付き呼び出し。
    fn call_with_arg(&mut self, a: i32);
    /// 引数なし呼び出し。
    fn call_no_arg(&mut self);
}

/// 先に要素数を読み取り、その回数だけ順に引数付き呼び出しを行う。
pub fn call_items_with_arg(items: &mut [&mut dyn ItemWithArg], a: i32) {
    let count = items.len();
    for i in 0..count {
        items[i].call_with_arg(a);
    }
}

/// 先に要素数を読み取り、その回数だけ順に引数なし呼び出しを行う。
pub fn call_items_no_arg(items: &mut [&mut dyn ItemWithArg]) {
    let count = items.len();
    for i in 0..count {
        items[i].call_no_arg();
    }
}

/// メモリイメージ上の int 読み取り：base + 0x7c の int をポインタとして辿り、+0x20 の int が 2 なら 256、それ以外は 0。
pub fn world_flag_value(image: &[u8], base: usize) -> i32 {
    let read_i32 = |addr: usize| -> i32 {
        i32::from_le_bytes([image[addr], image[addr + 1], image[addr + 2], image[addr + 3]])
    };
    let v = read_i32(base + 0x7c) as u32 as usize;
    if read_i32(v + 0x20) != 2 { 0 } else { 256 }
}

/// 車両同期実行のシーム群（タイマ・割当・ジョブ生成・各仮想呼び出しは後段）。
pub trait VehicleSyncSeams {
    /// タイママーカー。
    fn timer_mark(&mut self, name: &str);
    /// 仮想呼び出し群（番号で区別する記録用シーム）。
    fn vcall(&mut self, which: u16, arg: i32);
    /// アロケータ現在位置（mark）を返す。
    fn allocator_mark(&self) -> i32;
    /// アロケータ位置を設定する。
    fn set_allocator_mark(&mut self, mark: i32);
    /// サイズ見積り（仮想呼び出し）。
    fn estimate_size(&self, ai_count: i32) -> i32;
    /// ワールドフラグ値。
    fn world_flag(&self) -> i32;
}

/// 車両同期の手順モデル：マーカー開始、見積り、割当位置の前進（128 境界丸め）、ジョブ生成と
/// 一連の呼び出し、割当位置の復元、マーカー終了（部分着地：実体呼び出しはシーム）。
/// ジョブ生成に失敗した場合は見積り直後で終了する。
pub fn run_vehicle_sync<S: VehicleSyncSeams>(seams: &mut S, ai_count: i32, job_created: bool) -> Option<i32> {
    seams.timer_mark("TtDoVehiclesSynchronously");
    seams.vcall(0x1c, 0);
    let size = seams.estimate_size(ai_count);
    let mark = seams.allocator_mark();
    seams.set_allocator_mark(mark + ((size + 0x7f) & !0x7f));
    if !job_created {
        return None;
    }
    seams.vcall(0x24, seams.world_flag());
    seams.vcall(0x91a0, 0);
    seams.vcall(0x0c, 0xb);
    seams.vcall(0x51b0, 0);
    seams.vcall(0x10, 0);
    seams.vcall(0x4380, 0);
    seams.vcall(0x91b0, 0);
    seams.vcall(0x4370, 0);
    seams.vcall(0x28, ai_count);
    seams.set_allocator_mark(mark);
    seams.timer_mark("Et");
    Some(mark)
}

/// 既定値初期化の外部由来値（実行時設定・グローバル）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RuntimeDefaults {
    /// 実行時 float 設定（その 132 番）。
    pub setting_132: f32,
    /// 実行時 float 設定（その 255 番）。
    pub setting_255: f32,
    /// グローバル引数値。
    pub global_arg1: f32,
}

/// 既定値で初期化される物理設定レコード。
#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsDefaults {
    /// オフセット 0x00 の vtable 値。
    pub vtable_value: u32,
    /// オフセット 0x06 の u16。
    pub flag_at_06: u16,
    /// オフセット 0x08。
    pub m_08: f32,
    /// オフセット 0x0c。
    pub m_0c: f32,
    /// オフセット 0x10。
    pub m_10: f32,
    /// オフセット 0x14。
    pub m_14: f32,
    /// オフセット 0x18。
    pub m_18: f32,
    /// オフセット 0x1c。
    pub m_1c: f32,
    /// オフセット 0x20。
    pub m_20: f32,
    /// オフセット 0x24。
    pub m_24: f32,
    /// オフセット 0x28。
    pub m_28: f32,
    /// オフセット 0x2c。
    pub m_2c: f32,
}

impl PhysicsDefaults {
    /// トレース順に既定値を書き込む（部分着地：外部由来値は引数、vtable は値モデル）。
    pub fn initialize(rt: &RuntimeDefaults) -> Self {
        let mut o = PhysicsDefaults { vtable_value: 0, flag_at_06: 0, m_08: 0.0, m_0c: 0.0, m_10: 0.0, m_14: 0.0, m_18: 0.0, m_1c: 0.0, m_20: 0.0, m_24: 0.0, m_28: 0.0, m_2c: 0.0 };
        o.m_08 = 1000.0;
        o.m_0c = rt.setting_132;
        o.flag_at_06 = 1;
        o.vtable_value = 0x010e_62a4;
        o.m_10 = rt.setting_255;
        o.m_14 = rt.global_arg1;
        o.m_1c = 1.0;
        o.m_18 = 1.0;
        o.m_28 = 0.0;
        o.m_24 = 0.0;
        o.m_20 = 0.0;
        o.m_2c = 2000.0;
        o
    }
}

/// アクターのリスナ登録シーム。
pub trait ActorListenerSeam {
    /// アクターのリスナ集合に自分が含まれるか（インデックス、無ければ負）。
    fn listener_index(&self, actor: usize) -> i32;
    /// アクターへリスナを登録する。
    fn register_listener(&mut self, actor: usize);
    /// 登録解除する。
    fn unregister_listener(&mut self, actor: usize);
}

/// エンティティ形状へのアクター追加モデル。
#[derive(Debug, Default)]
pub struct EntityShapeModel {
    /// アクターエントリ群。
    pub actor_entries: Vec<usize>,
}

impl EntityShapeModel {
    /// null は false、重複は false、それ以外は末尾へ追加し、リスナ未登録なら登録して true。
    pub fn add_actor<S: ActorListenerSeam>(&mut self, seam: &mut S, actor: Option<usize>) -> bool {
        let actor = match actor {
            None => return false,
            Some(a) => a,
        };
        for e in &self.actor_entries {
            if *e == actor { return false; }
        }
        self.actor_entries.push(actor);
        if seam.listener_index(actor) < 0 {
            seam.register_listener(actor);
        }
        true
    }
    /// 全エントリを走査し、自分のリスナ登録があるアクターから解除してエントリを消去する（部分着地：解除条件の詳細はシーム）。
    pub fn teardown_listeners<S: ActorListenerSeam>(&mut self, seam: &mut S) {
        let mut i = 0;
        while i < self.actor_entries.len() {
            let actor = self.actor_entries[i];
            if seam.listener_index(actor) >= 0 {
                seam.unregister_listener(actor);
                self.actor_entries.clear();
            }
            i += 1;
        }
    }
}

/// AABB（最小・最大の 4 成分）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb4 {
    /// 最小側 4 成分。
    pub min: [f32; 4],
    /// 最大側 4 成分。
    pub max: [f32; 4],
}

/// 一時オブジェクト構築のシーム。
pub trait TempObjectSeam {
    /// 一時オブジェクトを構築する（引数 a と AABB を渡す）。
    fn construct_temporary(&mut self, a: i32, aabb: &Aabb4);
}

/// MOPP 修飾子のモデル。
pub struct MoppModifierModel {
    /// オフセット 0x1c。
    pub m_1c: i32,
    /// 構築に使った AABB。
    pub aabb: Aabb4,
}

impl MoppModifierModel {
    /// AABB を ±1e10 で初期化し一時オブジェクト構築シームを呼び、最後に m_1c を 0 にする（部分着地）。
    /// 引数 c はメンバ初期化で入るが構築末尾で 0 に上書きされる。
    pub fn construct<S: TempObjectSeam>(seam: &mut S, a: i32, c: i32) -> Self {
        let mut o = MoppModifierModel { m_1c: c, aabb: Aabb4 { min: [0.0; 4], max: [0.0; 4] } };
        o.aabb.max = [1e10; 4];
        o.aabb.min = [-1e10; 4];
        seam.construct_temporary(a, &o.aabb);
        o.m_1c = 0;
        o
    }
}

/// 子追加前処理のシーム。
pub trait ChildPreSeam {
    /// 子追加前の前処理呼び出し。
    fn pre_add(&mut self, child: usize);
}

/// 子リストを持つコンテナ。
#[derive(Debug, Default)]
pub struct ContainerModel {
    /// 子リスト。
    pub children: Vec<usize>,
}

impl ContainerModel {
    /// 前処理シームを呼んでから子を末尾へ追加する。
    pub fn add_child<S: ChildPreSeam>(&mut self, seam: &mut S, child: usize) {
        seam.pre_add(child);
        self.children.push(child);
    }
}

