//! m04: 0x0046d150, 0x00470d10, 0x00478040, 0x004690f0, 0x00475710 の下書き。

// ---------- 0x0046d150 ----------

/// ジオメトリ（頂点色の列）。
pub struct Geom {
    /// 頂点色。
    pub colors: Vec<[f32; 4]>,
    /// 変更通知 seam（引数はフラグ 4）。
    pub notify: Box<dyn FnMut(u32)>,
    /// カリング状態。
    pub culled: bool,
}

/// 0x0046d150 の所有者。
pub struct ColorOwner {
    /// 自身の色。
    pub color: [f32; 4],
    /// 第1ジオメトリ。
    pub geom24: Option<Geom>,
    /// 第2ジオメトリ。
    pub geom28: Option<Geom>,
}

impl ColorOwner {
    /// 0x0046d150: 色を保持し、第1ジオメトリがあれば両ジオメトリの全頂点色を
    /// 書き換えて notify(4) し、第2ジオメトリを a<0.001 でカリング設定する。
    /// 原典は第2ジオメトリを無条件に解参照する（無い場合は未定義動作のため
    /// ここでは存在する場合のみ処理し記録のみ）。
    pub fn apply_color(&mut self, c: [f32; 4]) {
        self.color = c;
        if self.geom24.is_some() {
            {
                let g = self.geom24.as_mut().unwrap();
                for col in g.colors.iter_mut() {
                    *col = self.color;
                }
                (g.notify)(4);
            }
            if let Some(g) = self.geom28.as_mut() {
                for col in g.colors.iter_mut() {
                    *col = self.color;
                }
                (g.notify)(4);
                g.culled = c[3] < 0.001;
            }
        }
    }
}

// ---------- 0x00470d10 ----------

/// 0x00470d10 の seam 群。
pub struct NpcSeams {
    /// 種別ごとの適用（種別, a2, a3）。
    pub apply_kind: Box<dyn FnMut(i32, i32, i32)>,
    /// 名前の取得。
    pub get_name: Box<dyn FnMut(usize) -> String>,
    /// パスの取得（成功時のみ Some）。
    pub get_path: Box<dyn FnMut(usize, &str) -> Option<String>>,
    /// 読み込み。
    pub load: Box<dyn FnMut(&str, i32, i32)>,
}

/// 0x00470d10 の所有者。
pub struct NpcOwner {
    /// NPC トークン（キャスト結果）。
    pub npc: Option<usize>,
}

impl NpcOwner {
    /// 0x00470d10: flags が非0で NPC がいれば、bit2→種別2, bit4→種別4,
    /// bit8→種別3 の順に適用し、名前→パス→読み込みを行う。
    pub fn run(&mut self, flags: i32, a2: i32, a3: i32, seams: &mut NpcSeams) {
        if flags != 0 {
            if let Some(npc) = self.npc {
                if (flags & 2) != 0 {
                    (seams.apply_kind)(2, a2, a3);
                }
                if (flags & 4) != 0 {
                    (seams.apply_kind)(4, a2, a3);
                }
                if (flags & 8) != 0 {
                    (seams.apply_kind)(3, a2, a3);
                }
                let name = (seams.get_name)(npc);
                if let Some(path) = (seams.get_path)(npc, &name) {
                    (seams.load)(&path, a2, a3);
                }
            }
        }
    }
}

// ---------- 0x00478040 ----------

/// プロパティ探索のノード。
pub struct PropNode {
    /// 子オブジェクトのインデックス列。
    pub children: Vec<usize>,
    /// ノードかどうか。
    pub is_node: bool,
    /// 種別3プロパティの種別（プロパティが無い場合は None）。
    pub prop3_type: Option<i32>,
}

/// 0x00478040 の世界。
pub struct PropWorld {
    /// オブジェクト群。
    pub nodes: Vec<PropNode>,
    /// 見つからない場合の fallback seam（対象関数 0x00477fa0 相当）。
    pub fallback: Box<dyn FnMut(usize) -> Option<usize>>,
}

/// 0x00478040: 子を末尾から走査し、各子ノードの最初の子が持つ種別3プロパティの
/// 種別が 7..=11 ならその子を返す。子が無いか見つからなければ fallback を呼ぶ。
pub fn find_lighting(world: &mut PropWorld, root: usize) -> Option<usize> {
    let count = world.nodes[root].children.len();
    if count == 0 {
        return (world.fallback)(root);
    }
    let mut n = count - 1;
    loop {
        let object = world.nodes[root].children[n];
        if world.nodes[object].is_node {
            let first = world.nodes[object].children.first().copied();
            if let Some(first) = first {
                if let Some(t) = world.nodes[first].prop3_type {
                    if (7..=11).contains(&t) {
                        return Some(first);
                    }
                }
            }
        }
        if n == 0 {
            break;
        }
        n -= 1;
    }
    (world.fallback)(root)
}

// ---------- 0x004690f0 ----------

/// vtable トークン（原典の vtable アドレス 0x00dbe7e4 を証拠として保持）。
pub const VTABLE_TOKEN: usize = 0x00db_e7e4;

/// 0x004690f0 の所有者（コンストラクタ相当）。
pub struct InitOwner {
    /// フィールド 0x90。
    pub value090: i32,
    /// フィールド 0xBC。
    pub value0bc: i32,
    /// フィールド 0xC0。
    pub value0c0: i32,
    /// フィールド 0xC4。
    pub value0c4: i32,
    /// vtable トークン。
    pub vtable: usize,
    /// 基底初期化 seam。
    pub init: Box<dyn FnMut(i32)>,
}

impl InitOwner {
    /// 0x004690f0: 基底初期化を呼び、4フィールドを 0 にし、vtable を設定する。
    pub fn initialize(&mut self, value: i32) {
        (self.init)(value);
        self.value090 = 0;
        self.value0bc = 0;
        self.value0c0 = 0;
        self.vtable = VTABLE_TOKEN;
        self.value0c4 = 0;
    }
}

// ---------- 0x00475710 ----------

/// 子コンポーネント。
pub struct ChildPart {
    /// 値を返す seam。
    pub value: Box<dyn Fn() -> f32>,
}

/// 0x00475710 の所有者。
pub struct ChildOwner {
    /// 子。
    pub child: Option<ChildPart>,
}

impl ChildOwner {
    /// 0x00475710: 子があればそのコンポーネントの値を、なければ 0.0 を返す。
    pub fn child_value(&self) -> f32 {
        match &self.child {
            Some(child) => (child.value)(),
            None => 0.0,
        }
    }
}
