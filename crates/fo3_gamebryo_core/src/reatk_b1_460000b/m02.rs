//! m02: 0x0046bff0, 0x0046d620, 0x00471570, 0x00477bc0, 0x0047f750 の下書き。

// ---------- 0x0046bff0 ----------

/// 双方向リストのノード（アリーナ内インデックスで連結）。
pub struct SweepNode {
    /// アイテムトークン。
    pub item: usize,
    /// アイテムの done 状態。
    pub done: bool,
    /// 次ノードのインデックス。
    pub next: Option<usize>,
    /// 前ノードのインデックス。
    pub prev: Option<usize>,
    /// 生存フラグ（除去済みは false）。
    pub alive: bool,
}

/// 双方向リスト。
pub struct SweepList {
    /// ノード群。
    pub nodes: Vec<SweepNode>,
    /// 先頭ノード。
    pub head: Option<usize>,
    /// 末尾ノード。
    pub tail: Option<usize>,
    /// 要素数。
    pub count: usize,
}

/// 0x0046bff0 の seam 群。
pub struct SweepSeams {
    /// アイテム処理。
    pub process: Box<dyn FnMut(usize)>,
    /// アイテム破棄。
    pub destroy: Box<dyn FnMut(usize)>,
    /// アイテム解放。
    pub free_item: Box<dyn FnMut(usize)>,
    /// 先頭除去（リスト自身の除去関数が未同定のため seam）。
    pub remove_head: Box<dyn FnMut(&mut SweepList)>,
    /// 末尾除去（同上）。
    pub remove_tail: Box<dyn FnMut(&mut SweepList)>,
    /// ノード解放。
    pub free_node: Box<dyn FnMut(usize)>,
}

/// 0x0046bff0 の所有者。
pub struct SweepOwner {
    /// リスト。
    pub list: SweepList,
}

impl SweepOwner {
    /// アイテム列（トークン, done）から所有者を構築する。
    pub fn new(items: Vec<(usize, bool)>) -> Self {
        let len = items.len();
        let nodes: Vec<SweepNode> = items
            .into_iter()
            .enumerate()
            .map(|(i, (item, done))| SweepNode {
                item,
                done,
                next: if i + 1 < len { Some(i + 1) } else { None },
                prev: if i > 0 { Some(i - 1) } else { None },
                alive: true,
            })
            .collect();
        SweepOwner {
            list: SweepList {
                head: if len > 0 { Some(0) } else { None },
                tail: if len > 0 { Some(len - 1) } else { None },
                count: len,
                nodes,
            },
        }
    }
    /// 生存ノードのアイテム列。
    pub fn remaining_items(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut cur = self.list.head;
        while let Some(idx) = cur {
            let node = &self.list.nodes[idx];
            if node.alive {
                out.push(node.item);
            }
            cur = node.next;
        }
        out
    }
    /// ノード除去（原典 List::Remove: 先頭/末尾は専用 seam、中間は連結し直して解放）。
    fn remove(&mut self, idx: usize, seams: &mut SweepSeams) {
        if Some(idx) == self.list.head {
            (seams.remove_head)(&mut self.list);
        } else if Some(idx) == self.list.tail {
            (seams.remove_tail)(&mut self.list);
        } else {
            let (prev, next) = (self.list.nodes[idx].prev, self.list.nodes[idx].next);
            if let Some(p) = prev {
                self.list.nodes[p].next = next;
            }
            if let Some(n) = next {
                self.list.nodes[n].prev = prev;
            }
            self.list.nodes[idx].alive = false;
            (seams.free_node)(idx);
            self.list.count -= 1;
        }
    }
    /// 0x0046bff0: 全ノードを走査し、done なアイテムを除去・破棄・解放する。
    pub fn sweep(&mut self, seams: &mut SweepSeams) {
        let mut cur = self.list.head;
        while let Some(idx) = cur {
            // GetNext: item を読み、走査位置を次へ進める。
            let (item, done, next) = {
                let node = &self.list.nodes[idx];
                (node.item, node.done, node.next)
            };
            cur = next;
            (seams.process)(item);
            if done {
                self.remove(idx, seams);
                (seams.destroy)(item);
                (seams.free_item)(item);
            }
        }
    }
}

// ---------- 0x0046d620 ----------

/// 0x0046d620 の seam 群。
pub struct ShapeSeams {
    /// グローバル原点（未同定の定数値のため seam）。
    pub origin: [f32; 3],
    /// 既定の回転行列（同上）。
    pub identity: [f32; 9],
    /// 回転行列を構築する seam。
    pub build_rotation: Box<dyn Fn(f32, f32, f32) -> [f32; 9]>,
}

/// 生成される形状。
pub enum Shape {
    /// 回転なし形状（原点, 位置）。
    Plain {
        /// 第1引数（グローバル原点）。
        a: [f32; 3],
        /// 第2引数（所有者の位置）。
        b: [f32; 3],
    },
    /// 回転あり形状（原点, 位置, 既定行列, 構築した回転行列）。
    Rotated {
        /// 第1引数（グローバル原点）。
        a: [f32; 3],
        /// 第2引数（所有者の位置）。
        b: [f32; 3],
        /// 構築時に渡される既定行列。
        preset: [f32; 9],
        /// 後から代入される回転行列。
        rot: [f32; 9],
    },
}

/// 0x0046d620: r の各成分を順に |成分| > 0.01 で判定し、回転ありなら
/// 回転形状を作って回転行列を構築・代入し、なければ通常形状を作る。
pub fn make_shape(pos: [f32; 3], r: [f32; 3], seams: &ShapeSeams) -> Shape {
    let mut rotated = false;
    if r[0].abs() > 0.01 {
        rotated = true;
    }
    if r[1].abs() > 0.01 {
        rotated = true;
    }
    if r[2].abs() > 0.01 {
        rotated = true;
    }
    if rotated {
        let rot = (seams.build_rotation)(r[0], r[1], r[2]);
        Shape::Rotated { a: seams.origin, b: pos, preset: seams.identity, rot }
    } else {
        Shape::Plain { a: seams.origin, b: pos }
    }
}

// ---------- 0x00471570 ----------

/// 部位（親トークン、モデルトークン、シーン）。
pub struct Part {
    /// 親トークン。
    pub parent: usize,
    /// モデルトークン。
    pub model: usize,
    /// シーントークン。
    pub scene: Option<usize>,
}

/// 0x00471570 の seam 群。
pub struct PartSeams {
    /// シーンの切り離し。
    pub detach_scene: Box<dyn FnMut(usize)>,
    /// キュー経由かどうか。
    pub use_queue: Box<dyn Fn() -> bool>,
    /// シーンの後片付け。
    pub scene_cleanup: Box<dyn FnMut(usize)>,
    /// キューへの登録。
    pub queue_push: Box<dyn FnMut(usize)>,
    /// モデルのパス取得。
    pub model_path: Box<dyn FnMut(usize) -> String>,
    /// ローダへの読み込み依頼。
    pub loader_load: Box<dyn FnMut(&str, bool, bool)>,
}

/// 0x00471570: シーンがあれば切り離し、キュー判定に応じて後片付けか登録を行い、
/// モデルのパスを読み込ませてシーンを空にする。clear なら親とモデルを差し替える。
pub fn replace_part(part: &mut Part, clear: bool, replacement: usize, seams: &mut PartSeams) {
    if let Some(scene) = part.scene {
        (seams.detach_scene)(scene);
        if !(seams.use_queue)() {
            (seams.scene_cleanup)(scene);
        } else {
            (seams.queue_push)(scene);
        }
        let path = (seams.model_path)(part.model);
        (seams.loader_load)(&path, true, true);
        part.scene = None;
    }
    if clear {
        part.parent = 0;
        part.model = replacement;
    }
}

// ---------- 0x00477bc0 ----------

/// 球判定の対象オブジェクト。
pub struct SphereObj {
    /// フラグ（bit0 が対象外指定）。
    pub flags: u8,
    /// バウンド（中心, 半径）。None はバウンドなし。
    pub bound: Option<([f32; 3], f32)>,
    /// ノードである場合の識別トークン。
    pub node: Option<usize>,
    /// 子オブジェクトのインデックス列。
    pub children: Vec<usize>,
}

/// 0x00477bc0 の世界。
pub struct SphereWorld {
    /// オブジェクト群。
    pub objects: Vec<SphereObj>,
    /// 葉の収集 seam。
    pub collect: Box<dyn FnMut(usize)>,
    /// 葉のテスト seam（origin, 引数トークン, true）。
    pub test: Box<dyn FnMut([f32; 3], usize, bool) -> bool>,
}

/// 0x00477bc0: 球に重なる視覚オブジェクトを再帰的に辿り、葉を収集・テストする。
/// block_flagged が真なら flags bit0 のオブジェクトを除外する。
pub fn sphere_collect(
    world: &mut SphereWorld,
    obj: Option<usize>,
    block_flagged: bool,
    origin: [f32; 3],
    radius: f32,
    arg: usize,
) -> bool {
    let mut result = false;
    if let Some(idx) = obj {
        let (flags, bound) = {
            let o = &world.objects[idx];
            (o.flags, o.bound)
        };
        if !block_flagged || (flags & 1) == 0 {
            let (center, r) = match bound {
                Some(b) if b.1 != 0.0 => b,
                _ => return false,
            };
            let d = [center[0] - origin[0], center[1] - origin[1], center[2] - origin[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if len < r + radius {
                let (is_node, children) = {
                    let o = &world.objects[idx];
                    (o.node.is_some(), o.children.clone())
                };
                if is_node {
                    for child in children {
                        if sphere_collect(world, Some(child), block_flagged, origin, radius, arg) {
                            result = true;
                        }
                    }
                } else {
                    (world.collect)(idx);
                    if (world.test)(origin, arg, true) {
                        result = true;
                    }
                }
            }
        }
    }
    result
}

// ---------- 0x0047f750 ----------

/// 保存対象エンティティ。
pub struct SaveEnt {
    /// フォームID。
    pub form: i32,
    /// IDバイト列の先頭ワード。
    pub idb: i32,
}

/// 保存ライタ（バイト列と現在位置）。
pub struct SaveWriter {
    /// 出力バッファ。
    pub buf: Vec<u8>,
    /// ログ対象エンティティ。
    pub ent: Option<SaveEnt>,
    /// チャンク形式かどうか。
    pub chunked: bool,
    /// ログ出力フラグ。
    pub log_flag: bool,
}

/// 0x0047f750 のログ系 seam 群。
pub struct SaveLogSeams {
    /// フォームからオブジェクトを引く。
    pub lookup: Box<dyn FnMut(i32) -> usize>,
    /// オブジェクトの ID を取得する。
    pub get_id: Box<dyn FnMut(usize) -> i32>,
    /// ログ出力（書式化済み文字列）。
    pub log: Box<dyn FnMut(String)>,
}

fn patch_i16(buf: &mut [u8], pos: usize, value: i16) {
    buf[pos..pos + 2].copy_from_slice(&value.to_le_bytes());
}

/// 0x0047f750: BLOK ヘッダと仮サイズ・仮カウントを書き、アイテムを処理して
/// カウントを数え、カウントとブロックサイズを書き戻す。
pub fn save_list(
    writer: &mut SaveWriter,
    items: &[Option<usize>],
    process: &mut dyn FnMut(usize),
    seams: &mut SaveLogSeams,
) {
    let start = writer.buf.len();
    let mut size_pos: Option<usize> = None;
    if writer.chunked {
        writer.buf.extend_from_slice(b"BLOK");
        size_pos = Some(writer.buf.len());
        writer.buf.extend_from_slice(&0i16.to_le_bytes());
    }
    let mut count: i16 = 0;
    let count_pos = writer.buf.len();
    writer.buf.extend_from_slice(&0i16.to_le_bytes());
    for (i, node) in items.iter().enumerate() {
        if i + 1 == items.len() && node.is_none() {
            break;
        }
        if let Some(item) = node {
            process(*item);
            count += 1;
        }
    }
    patch_i16(&mut writer.buf, count_pos, count);
    if writer.log_flag {
        if let Some(ent) = &writer.ent {
            let end = writer.buf.len();
            let object = (seams.lookup)(ent.form);
            let id = (seams.get_id)(object);
            (seams.log)(format!(
                "size={} form={:08X} id={} flags={:08X} line={} file=InventoryChanges.cpp",
                end - start, ent.form, id, ent.idb, 0x2386
            ));
        }
    }
    if writer.chunked {
        let pos = writer.buf.len();
        let sp = size_pos.unwrap();
        patch_i16(&mut writer.buf, sp, (pos - sp) as i16);
    }
}
