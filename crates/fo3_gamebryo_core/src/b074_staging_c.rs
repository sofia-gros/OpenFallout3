//! ステージングブロック補遺の下書き群（リンク表・float/ポインタ初期化・統計蓄積）。

/// 双方向リンク表。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BitLinks {
    /// リンクビット表。
    pub links: Vec<u32>,
}

impl BitLinks {
    /// A→B と B→A の両ビットを立てる。
    pub fn set_link(&mut self, index_a: i32, index_b: i32) {
        self.links[index_a as usize] |= 1u32 << index_b;
        self.links[index_b as usize] |= 1u32 << index_a;
    }
}

/// float とポインタで初期化されるホルダのシーム。
pub trait HolderInitSeam {
    /// ホルダ初期化（float, ポインタ識別子）。
    fn init_holder(&mut self, f: f32, p: usize);
}

/// ホルダ初期化後に 2 つのアドレス値を格納するオブジェクト。
pub struct FloatPointerObject {
    /// オフセット 0x00 のアドレス値。
    pub m_00: u32,
    /// オフセット 0x10 のアドレス値。
    pub m_10: i32,
}

impl FloatPointerObject {
    /// ホルダ初期化シームを呼んだ後に 2 値を格納する（部分着地）。
    pub fn init<S: HolderInitSeam>(seam: &mut S, f: f32, p: usize) -> Self {
        seam.init_holder(f, p);
        FloatPointerObject { m_00: 0x010e_8ab0, m_10: 0x010e_8a90u32 as i32 }
    }
}

/// 統計レイアウト。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatsLayout {
    /// 基礎値。
    pub base: i32,
    /// サイズ表。
    pub sizes: Vec<i32>,
    /// インデックス表。
    pub indices: Vec<i32>,
}

/// 統計の蓄積先。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsAccumulator {
    /// 合計。
    pub total: i32,
    /// 配列長。
    pub array_length: i32,
    /// 最大制御点サイズ。
    pub max_control_point: i32,
    /// 平均。
    pub average: f32,
}

/// レイアウトに従って統計を蓄積する：基礎値を合計と配列長へ加え、各インデックス先サイズを
/// 合計へ加えて最大値を追跡し、最後にインデックス数を配列長へ加えて平均を求める。
pub fn accumulate_stats(layout: &StatsLayout, stats: &mut StatsAccumulator) {
    stats.total += layout.base;
    stats.array_length += layout.base;
    for i in 0..layout.indices.len() {
        let size = layout.sizes[layout.indices[i] as usize];
        stats.total += size;
        stats.max_control_point = if stats.max_control_point > size { stats.max_control_point } else { size };
    }
    stats.array_length += layout.indices.len() as i32;
    stats.average = stats.total as f32 / stats.array_length as f32;
}

/// 名前付きツリーノード。
#[derive(Debug)]
pub struct NamedNode {
    /// 名前（None あり）。
    pub name: Option<String>,
    /// 子群。
    pub children: Vec<NamedNode>,
}

/// ASCII 大文字小文字を無視して文字列を比較する（等しければ true）。
pub fn compare_case_insensitive(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).all(|(x, y)| x.eq_ignore_ascii_case(&y))
}

impl NamedNode {
    /// 子孫から名前で探す（自分は含めない走査は呼び出し側の構造に従う）。
    pub fn find_child_by_name(&self, name: &str) -> Option<&NamedNode> {
        for c in &self.children {
            if let Some(n) = &c.name {
                if compare_case_insensitive(n, name) { return Some(c); }
            }
            if let Some(found) = c.find_child_by_name(name) { return Some(found); }
        }
        None
    }
}

/// ツリー所有者からの名前検索：名前が null またはルート無しなら None、ルート名が一致すればルート、
/// それ以外はルートの子孫検索へ委ねる。
pub fn find_node_by_name<'a>(root: Option<&'a NamedNode>, name: Option<&str>) -> Option<&'a NamedNode> {
    let name = name?;
    let root = root?;
    if let Some(rn) = &root.name {
        // 原典の比較関数は一致時に 0 を返す strcmp 形式で、その否定が一致条件になる。
        if compare_case_insensitive(rn, name) {
            return Some(root);
        }
    }
    root.find_child_by_name(name)
}

/// 値適用先アイテムのシーム。
pub trait ApplyTarget {
    /// 値を適用する。
    fn apply(&mut self, value: i32);
}

/// 先に要素数を読み取り、その回数だけ順に値を適用する。
pub fn apply_to_all(items: &mut [&mut dyn ApplyTarget], value: i32) {
    let count = items.len();
    for i in 0..count {
        items[i].apply(value);
    }
}
