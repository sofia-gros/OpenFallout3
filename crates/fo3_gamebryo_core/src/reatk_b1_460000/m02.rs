//! m02: 0x0046db30, 0x00470b00, 0x0047d230, 0x00469050, 0x00470600,
//! 0x00474fe0, 0x0047b220, 0x0047f8b0, 0x0047b500, 0x0046e700 の下書き。

/// 参照カウンタ付きオブジェクト（0x0046db30 用）。
pub struct RefCounted {
    /// 参照数。
    pub refs: i32,
    /// 破棄済みかどうか。
    pub destroyed: bool,
}

impl RefCounted {
    /// 参照を1つ減らし、0 になったら破棄済みにする。破棄したら true。
    pub fn release(&mut self) -> bool {
        self.refs -= 1;
        if self.refs == 0 {
            self.destroyed = true;
            return true;
        }
        false
    }
}

/// 参照を保持するポインタ（0x0046db30 用）。
#[derive(Default)]
pub struct RefPtr {
    /// 保持先。
    pub target: Option<RefCounted>,
}

impl RefPtr {
    /// 保持があれば release し、その後に空へ戻す（原典の順序）。
    pub fn clear(&mut self) {
        if let Some(old) = &mut self.target {
            old.release();
        }
        self.target = None;
    }
}

/// 0x0046db30: 両ポインタを clear し、種別に 3 を代入する構築。
pub struct KindThree {
    /// 種別。
    pub kind: i32,
    /// 1つ目のポインタ。
    pub a: RefPtr,
    /// 2つ目のポインタ。
    pub b: RefPtr,
}

impl KindThree {
    /// 原典の構築順: a.clear()、b.clear()、kind=3。
    pub fn new(mut a: RefPtr, mut b: RefPtr) -> Self {
        a.clear();
        b.clear();
        Self { kind: 3, a, b }
    }
}

/// モデルスロット（0x00470b00 用）。
#[derive(PartialEq, Debug)]
pub struct ModelSlot {
    /// 識別子。
    pub id: usize,
    /// 読み込まれたパス。
    pub loaded_path: Option<String>,
}

/// 0x00470b00 の結果: テーブル側を返したか、引数をそのまま返したか。
#[derive(PartialEq, Debug)]
pub enum ModelReturn {
    /// テーブルの要素を返した。
    Table(usize),
    /// 引数をそのまま返した。
    Source,
}

/// 0x00470b00: 引数がテーブルの当該要素でなく、かつ probe seam が成功したら
/// テーブル要素へパスを読み込み（load seam）、テーブル要素を返す。それ以外は引数を返す。
pub fn load_model_into_table(
    table: &mut [ModelSlot; 20],
    index: usize,
    source_id: usize,
    probe: &mut dyn FnMut(usize, &mut String) -> bool,
) -> ModelReturn {
    let mut path = String::new();
    if source_id != table[index].id && probe(source_id, &mut path) {
        table[index].loaded_path = Some(path);
        return ModelReturn::Table(index);
    }
    ModelReturn::Source
}

/// ゲート付き要素 seam（0x0047d230 用）。
pub trait GateItem {
    /// 条件問い合わせ seam。
    fn query(&mut self) -> bool;
    /// 実行 seam。
    fn act(&mut self);
}

/// 0x0047d230: 先頭要素だけを見て、存在し query が真なら act を呼ぶ。
pub fn run_first_gated(items: &mut [Option<Box<dyn GateItem>>]) {
    if !items.is_empty() {
        if let Some(item) = &mut items[0] {
            if item.query() {
                item.act();
            }
        }
    }
}

/// 3成分入力（0x00469050 用）。
#[derive(Clone, Copy)]
pub struct Input3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 0x00469050 の拡縮係数。
pub const SCALE_69050: f32 = 0.1428767293691635;

/// 4成分出力（0x00469050 用）。
#[derive(Default)]
pub struct Output4 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。原典の内部ベクトルでは未初期化（記録のみ・MAPPING 参照）。
    pub w: f32,
}

impl Output4 {
    /// 0x00469050: 入力を拡縮した内部ベクトルの各成分をコピーする。
    pub fn apply(&mut self, input: &Input3) {
        let vx = input.x * SCALE_69050;
        let vy = input.y * SCALE_69050;
        let vz = input.z * SCALE_69050;
        let vw = 0.0f32;
        self.x = vx;
        self.y = vy;
        self.z = vz;
        self.w = vw;
    }
}

/// 0x00470600: value へ second を代入し、seam へ (first, third) を渡す。
pub struct ValueThenCall {
    /// 保持値。
    pub value: i32,
}

impl ValueThenCall {
    /// 原典の順序どおりに代入してから呼ぶ。
    pub fn apply(&mut self, first: i32, second: i32, third: i32, seam: &mut dyn FnMut(i32, i32)) {
        self.value = second;
        seam(first, third);
    }
}

/// マネージャ seam（0x00474fe0 用）。
pub trait ManagerSeam {
    /// 2引数で呼ばれる処理 seam。
    fn register(&mut self, first: i32, second: i32);
}

/// 0x00474fe0: 2値を保持し result を 0 に戻し、両値が非0なら
/// マネージャ取得 seam（create=true）経由で登録 seam を呼ぶ。
pub struct PairRegister {
    /// 1つ目の値。
    pub first00: i32,
    /// 2つ目の値。
    pub second04: i32,
    /// 結果フィールド。
    pub result08: i32,
}

/// マネージャ取得 seam（0x00474fe0 用）。
pub trait ManagerProvider {
    /// create フラグ付きでマネージャを取得する seam。
    fn manager(&mut self, create: bool) -> &mut dyn ManagerSeam;
}

impl PairRegister {
    /// 原典の処理順で初期化と登録を行う。
    pub fn apply(&mut self, first: i32, second: i32, provider: &mut dyn ManagerProvider) {
        self.first00 = first;
        self.second04 = second;
        self.result08 = 0;
        if first != 0 && second != 0 {
            provider.manager(true).register(first, second);
        }
    }
}

/// 0x0047b220: 正方行列の要素取得。範囲外は None（原典は 0）。
pub fn matrix_get(data: &[i32], size: usize, row: usize, column: usize) -> Option<&i32> {
    if row < size && column < size {
        data.get(size * row + column)
    } else {
        None
    }
}

/// 書き込み先 seam（0x0047f8b0 用）。
pub trait WriterSeam {
    /// 現在位置の問い合わせ。
    fn position(&self) -> u32;
    /// フラグの読み取り。
    fn flags(&self) -> u32;
    /// フラグの書き込み。
    fn set_flags(&mut self, flags: u32);
    /// 位置フィールドへの直接書き込み。
    fn set_position_field(&mut self, position: u32);
    /// 開始マーカー seam。
    fn begin_marker(&mut self) -> u32;
    /// 終了 seam（件数とマーカー）。
    fn finish(&mut self, count: u32, marker: u32);
}

/// 要素の書き込み seam（0x0047f8b0 用）。
pub trait WriteItem {
    /// writer へ書き込む。
    fn write_to(&mut self, writer: &mut dyn WriterSeam);
}

/// 0x0047f8b0: 位置とフラグを退避し、フラグ 0x400 で全要素を書き、
/// 件数とマーカーで終了 seam を呼び、位置とフラグを復元する。
pub fn write_all_with_marker(
    nodes: &mut [Option<Box<dyn WriteItem>>],
    writer: &mut dyn WriterSeam,
) {
    let old_position = writer.position();
    let old_flags = writer.flags();
    let mut count: u32 = 0;
    writer.set_position_field(0);
    writer.set_flags(0x400);
    let marker = writer.begin_marker();
    for node in nodes.iter_mut() {
        if let Some(item) = node {
            item.write_to(writer);
            count += 1;
        }
    }
    writer.finish(count, marker);
    writer.set_position_field(old_position);
    writer.set_flags(old_flags);
}

/// 次段 seam（0x0047b500 用）。
pub trait NextStage {
    /// 最終呼び出し seam。
    fn call(&mut self);
}

/// 要素 seam（0x0047b500 用）。
pub trait ChainItem {
    /// 次段を取り出す seam。
    fn next_stage(&mut self) -> &mut dyn NextStage;
}

/// 0x0047b500: dimension×dimension を走査し、要素があるマスだけ
/// next_stage seam 経由で call seam を呼ぶ。
pub fn chain_call_all(items: &mut [Option<Box<dyn ChainItem>>], dimension: usize) {
    let count = dimension;
    for x in 0..count {
        for y in 0..count {
            let slot = &mut items[dimension * x + y];
            if let Some(item) = slot {
                item.next_stage().call();
            }
        }
    }
}

/// テーブル seam（0x0046e700 用）。
pub trait LookupTable {
    /// キーを探し、見つけたかどうかを found へ書く seam。戻り値は検索自体の成否。
    fn lookup(&mut self, key: i32, found: &mut bool) -> bool;
    /// キーと値を登録する seam。
    fn insert(&mut self, key: i32, value: i32);
}

/// 0x0046e700: テーブルに既にキーがあれば何もしない。無ければ
/// カウンタへ amount を加算し、(key, 1) を登録する。
/// lookup の戻り値が偽なら found の確認は短絡される。
pub fn add_once(table: &mut dyn LookupTable, key: i32, amount: i32, counter: &mut i32) {
    let mut found = false;
    if table.lookup(key, &mut found) && found {
        return;
    }
    *counter += amount;
    table.insert(key, 1);
}
