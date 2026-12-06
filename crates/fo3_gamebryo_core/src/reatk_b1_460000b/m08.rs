//! m08: 0x0047e810, 0x0047d970, 0x004784f0, 0x0047af80, 0x0047dca0 の下書き。

// ---------- 0x0047e810 ----------

/// 個数エントリ（コンテナ側は count、インベントリ側は delta を使う）。
pub struct CountEntry {
    /// コンテナ側の個数。
    pub count: i32,
    /// インベントリ側の差分。
    pub delta: i32,
    /// フォームのインデックス。
    pub form: usize,
}

/// 0x0047e810 の所有者。
pub struct CountOwner {
    /// コンテナのノード列（末尾の None はセンチネル）。
    pub container: Option<Vec<Option<CountEntry>>>,
    /// エントリのノード列（末尾の None はセンチネル）。
    pub entries: Vec<Option<CountEntry>>,
    /// 数える対象かどうか（フォーム述語 seam）。
    pub counted: Box<dyn Fn(usize) -> bool>,
    /// コンテナにフォームが含まれるか。
    pub contains: Box<dyn Fn(usize) -> bool>,
}

fn count_items<'a>(nodes: &'a [Option<CountEntry>]) -> impl Iterator<Item = &'a CountEntry> {
    let len = nodes.len();
    nodes.iter().enumerate().filter_map(move |(i, n)| {
        if i + 1 == len && n.is_none() {
            None
        } else {
            n.as_ref()
        }
    })
}

/// 0x0047e810: コンテナ側の実効個数と、コンテナに無い正の差分を合計する。
/// 一致するエントリが無いコンテナ項目は加算後に負なら符号を反転する。
pub fn total_count(owner: &CountOwner) -> i32 {
    let mut total: i32 = 0;
    if let Some(nodes) = &owner.container {
        for entry in count_items(nodes) {
            let form = entry.form;
            if (owner.counted)(form) {
                let found = count_items(&owner.entries).find(|e| e.form == form);
                match found {
                    Some(e) => total += e.delta + entry.count,
                    None => {
                        total += entry.count;
                        if total < 0 {
                            total = -total;
                        }
                    }
                }
            }
        }
    }
    for entry in count_items(&owner.entries) {
        let form = entry.form;
        if (owner.counted)(form) {
            if owner.container.is_none() || (!(owner.contains)(form) && entry.delta > 0) {
                total += entry.delta;
            }
        }
    }
    total
}

// ---------- 0x0047d970 ----------

/// 0x0047d970 の seam 群。
pub struct ValueSeams {
    /// 初期値（グローバル定数の seam）。
    pub initial: f32,
    /// キャスト結果のバイト値（キャスト失敗時は None）。
    pub cast_byte: Option<u8>,
    /// コンポーネントの仮想呼び出し。
    pub call_v10: Box<dyn Fn()>,
    /// コスト取得（モード 0 で呼ばれる）。
    pub cost: Box<dyn Fn(i32) -> f64>,
    /// 単位数取得。
    pub units: Box<dyn Fn(usize) -> u32>,
    /// 対象への適用（対象, フォーム, 単価, 1.0, 1, 0）。
    pub apply_target: Box<dyn Fn(Option<usize>, usize, f32, f32, i32, i32) -> f32>,
    /// 刻み丸め。
    pub round_step: Box<dyn Fn(f32, f32) -> f32>,
    /// レベル生値（フォーム内フィールド）。
    pub level_raw: u16,
    /// レベルの除数（グローバル定数の seam）。
    pub level_divisor: f64,
    /// レベル値計算。
    pub level_value: Box<dyn Fn(u16, f32) -> f32>,
    /// 最終調整。
    pub adjust: Box<dyn Fn(f32) -> f32>,
    /// プレイヤーのコンポーネント。
    pub player_component: Option<usize>,
}

/// 0x0047d970: 種別から kind を決め（0x18/0x1A→4, 0x28→3, 他→5）、
/// キャストできればそのバイト値を、できなければ kind と種別に応じた
/// 計算経路で値を返す。kind==1 の経路は kind の取り得る値では到達しないが
/// 原典の構造どおり保持する。
pub fn value_of(type_id: u8, form: usize, seams: &ValueSeams) -> f32 {
    let mut result = seams.initial;
    let kind: i32 = match type_id {
        0x18 | 0x1A => 4,
        0x28 => 3,
        _ => 5,
    };
    match seams.cast_byte {
        None => {
            if kind == 1 {
                if type_id == 0x28 {
                    (seams.call_v10)();
                    let cost = (seams.cost)(0);
                    let per_unit = (cost / (seams.units)(form) as f32 as f64) as f32;
                    result = (seams.apply_target)(seams.player_component, form, per_unit, 1.0, 1, 0);
                }
                result = (seams.round_step)(result, 1.0);
            } else if type_id == 0x18 {
                let cost = (seams.cost)(0);
                let per_unit = (cost / (seams.units)(form) as f32 as f64) as f32;
                let level = (seams.level_raw as f64 / seams.level_divisor) as f32;
                result = (seams.adjust)((seams.level_value)(level as u16, per_unit));
            }
        }
        Some(byte) => {
            result = byte as f32;
        }
    }
    result
}

// ---------- 0x004784f0 ----------

/// 検索対象オブジェクト。
pub struct LookupObj {
    /// データトークン。
    pub data: usize,
}

/// 0x004784f0 の seam 群。
pub struct LookupSeams {
    /// データからレジストリを引く（キャスト相当）。
    pub registry_of: Box<dyn FnMut(usize) -> Option<usize>>,
    /// キーでマップを引く（エントリ列: (値, 名前)）。
    pub map_find: Box<dyn FnMut(usize, &str) -> Option<Vec<(f32, Option<String>)>>>,
}

/// 0x004784f0: レジストリのマップからキーで引き、prefix と前方一致する
/// 最初のエントリの値を返す。一致がなければ 0.0。
pub fn lookup_value(obj: Option<&LookupObj>, key: Option<&str>, prefix: &str, seams: &mut LookupSeams) -> f32 {
    let obj = match obj {
        Some(o) => o,
        None => return 0.0,
    };
    let registry = match (seams.registry_of)(obj.data) {
        Some(r) => r,
        None => return 0.0,
    };
    let entries = match (seams.map_find)(registry, key.unwrap_or("")) {
        Some(e) => e,
        None => return 0.0,
    };
    if !prefix.is_empty() {
        for (value, name) in &entries {
            if let Some(name) = name {
                if name.starts_with(prefix) {
                    return *value;
                }
            }
        }
    }
    0.0
}

// ---------- 0x0047af80 ----------

/// 0x0047af80 の seam 群。
pub struct ShiftSeams {
    /// 全セルの切り離し。
    pub detach_all: Box<dyn FnMut(&ShiftGrid)>,
    /// セルの切り離し（x, y）。
    pub detach: Box<dyn FnMut(u32, u32)>,
    /// アイテム移動（元x, 元y, 先x, 先y）。
    pub move_item: Box<dyn FnMut(u32, u32, u32, u32)>,
    /// タイル追加情報のクリア（x, y）。
    pub clear_pair: Box<dyn FnMut(u32, u32)>,
}

/// 0x0047af80 のグリッド。
pub struct ShiftGrid {
    /// 水平中心。
    pub center_x: i32,
    /// 垂直中心。
    pub center_y: i32,
    /// 辺の長さ。
    pub dim: u32,
}

impl ShiftGrid {
    /// 0x0047af80: 中心を移動し、寸法以上の移動なら全切り離し、そうでなければ
    /// X 方向・Y 方向の順に端から詰めるようにセルを移動する。
    pub fn shift(&mut self, dx: i32, dy: i32, seams: &mut ShiftSeams) {
        self.center_x += dx;
        self.center_y += dy;
        let dim = self.dim;
        if (dx.unsigned_abs() as u64) >= dim as u64 || (dy.unsigned_abs() as u64) >= dim as u64 {
            (seams.detach_all)(self);
            return;
        }
        let mut dx = dx;
        let mut dy = dy;
        while dx != 0 {
            if dx < 0 {
                for i in 0..dim {
                    let mut j = dim - 1;
                    (seams.detach)(j, i);
                    while j > 0 {
                        (seams.move_item)(j - 1, i, j, i);
                        j -= 1;
                    }
                    (seams.clear_pair)(j, i);
                }
                dx += 1;
            } else {
                for i in 0..dim {
                    let mut j = 0;
                    (seams.detach)(j, i);
                    while j < dim - 1 {
                        (seams.move_item)(j + 1, i, j, i);
                        j += 1;
                    }
                    (seams.clear_pair)(j, i);
                }
                dx -= 1;
            }
        }
        while dy != 0 {
            if dy < 0 {
                for j in 0..dim {
                    let mut i = dim - 1;
                    (seams.detach)(j, i);
                    while i > 0 {
                        (seams.move_item)(j, i - 1, j, i);
                        i -= 1;
                    }
                    (seams.clear_pair)(j, i);
                }
                dy += 1;
            } else {
                for j in 0..dim {
                    let mut i = 0;
                    (seams.detach)(j, i);
                    while i < dim - 1 {
                        (seams.move_item)(j, i + 1, j, i);
                        i += 1;
                    }
                    (seams.clear_pair)(j, i);
                }
                dy -= 1;
            }
        }
    }
}

// ---------- 0x0047dca0 ----------

/// サイズ計算対象エンティティ。
pub struct SizeEnt {
    /// フォームID。
    pub form: i32,
    /// 付随バイトの先頭ワード。
    pub b5: i32,
}

/// 0x0047dca0 の世界。
pub struct SizeWorld {
    /// チャンク形式かどうか。
    pub chunked: bool,
    /// ログ出力フラグ。
    pub log_flag: bool,
    /// ログ対象エンティティ。
    pub ent: Option<SizeEnt>,
}

/// 0x0047dca0 の seam 群。
pub struct SizeSeams {
    /// サブアイテムのサイズ（0, 0 で呼ばれる）。
    pub sub_size: Box<dyn FnMut(usize) -> u16>,
    /// フォームからオブジェクトを引く。
    pub lookup: Box<dyn FnMut(i32) -> usize>,
    /// オブジェクトの ID を取得する。
    pub get_id: Box<dyn FnMut(usize) -> i32>,
    /// ログ出力（書式化済み文字列）。
    pub log: Box<dyn FnMut(String)>,
}

/// 0x0047dca0: チャンク形式なら 6、常に 12 を加え、各サブアイテムの
/// サイズを加算した u16 を返す。ログフラグ時はエンティティ情報を出力する。
pub fn item_size(items: &[Option<usize>], world: &SizeWorld, seams: &mut SizeSeams) -> u16 {
    let mut size: u16 = 0;
    if world.chunked {
        size = 6;
    }
    size = size.wrapping_add(12);
    for (i, node) in items.iter().enumerate() {
        if i + 1 == items.len() && node.is_none() {
            break;
        }
        if let Some(item) = node {
            size = size.wrapping_add((seams.sub_size)(*item));
        }
    }
    if world.log_flag {
        if let Some(ent) = &world.ent {
            let object = (seams.lookup)(ent.form);
            let id = (seams.get_id)(object);
            (seams.log)(format!(
                "size={} form={:08X} id={} flags={:08X} line={}",
                size, ent.form, id, ent.b5, 0x530
            ));
        }
    }
    size
}
