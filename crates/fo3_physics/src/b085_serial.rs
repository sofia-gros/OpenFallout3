//! 統計・シリアライズ・辺展開・グリッド追加。

use crate::b085_pairs::ActorRef;
use crate::Vec4;

/// 統計収集シーム。
pub trait StatisticsSink {
    /// オブジェクト開始。
    fn begin_object(&mut self, name: &'static str);
    /// 配列追加。
    fn add_array(&mut self, name: &'static str, array_id: u32);
    /// 子オブジェクト追加。
    fn add_child(&mut self, name: &'static str);
    /// オブジェクト終了。
    fn end_object(&mut self);
}
/// 統計列の出力順: begin → 配列×3（第2データ群・第3データ群・第1データ群の順）→
/// 子 → end。配列の並びはトレース通り array14, array20, array08 の順。
pub fn statistics_emit(sink: &mut dyn StatisticsSink) {
    sink.begin_object("owner");
    sink.add_array("array", 14);
    sink.add_array("array", 20);
    sink.add_array("array", 8);
    sink.add_child("child");
    sink.end_object();
}

/// シリアライザシーム。
pub trait Serializer {
    /// 本体書込み。
    fn write_object(&mut self, tag: &'static str);
    /// 配列書込み（条件つき）。
    fn write_array(&mut self, tag: &'static str, bytes: usize);
    /// 終端。
    fn finish(&mut self);
}
/// メッシュ保存列: 本体→（所有フラグが立っていなければ）配列×2→終端。
/// 第3配列は別経路（vf08）で、同じくフラグ条件つき。
pub fn storage_mesh_save(s: &mut dyn Serializer, flags: [u32; 3], sizes: [usize; 3]) {
    s.write_object("mesh");
    for i in 0..3 {
        if flags[i] & 0x8000_0000 == 0 {
            s.write_array("array", sizes[i]);
        }
    }
    s.finish();
}

/// 単一配列オブジェクトの保存列: 本体→（フラグなしなら）配列→終端。
/// バイト数は size << 5（要素32バイト）。
pub fn single_array_save(s: &mut dyn Serializer, cap_flags: u32, size: u32) {
    s.write_object("object");
    if cap_flags & 0x8000_0000 == 0 {
        s.write_array("array", (size << 5) as usize);
    }
    s.finish();
}

/// 辺配列の展開: 一時配列（シームで構築）の要素を交互に複製して
/// 2倍長で出力する。容量不足時は「倍化か必要数か大きい方」へ拡張する。
pub fn expand_edges(temporary: &[Vec4], count: usize, out: &mut Vec<Vec4>) {
    let required = count * 2;
    if out.capacity() < required {
        let doubled = out.capacity() * 2;
        let new_cap = if required >= doubled { required } else { doubled };
        out.reserve(new_cap - out.len());
    }
    out.clear();
    let mut output = 0usize;
    for index in 0..count {
        out.insert(output, temporary[index]);
        output += 1;
        out.insert(output, temporary[index + 1]);
        output += 1;
    }
}

/// ペア配列の破棄走査: 各ペアについて、両側それぞれ「キー集合にキーが
/// 含まれればリスナ除去通知」を呼び、最後に配列を解放する（シーム）。
/// キー集合・通知・解放は名前つきシーム。
pub trait PairArrayHost {
    /// キーが集合に含まれるか。
    fn key_present(&self, actor: ActorRef, key: u32) -> bool;
    /// リスナ除去通知。
    fn notify_remove(&mut self, actor: ActorRef, key: u32);
    /// 配列解放。
    fn free_array(&mut self, elements: usize);
}
/// ペア配列を破棄する（走査順はトレース通り先頭から）。
pub fn pair_array_clear(pairs: &[(ActorRef, ActorRef)], host: &mut dyn PairArrayHost, key: u32, owned: bool) {
    for &(first, second) in pairs {
        if host.key_present(first, key) {
            host.notify_remove(first, key);
        }
        if host.key_present(second, key) {
            host.notify_remove(second, key);
        }
    }
    if owned {
        host.free_array(pairs.len());
    }
}

/// グリッドへの頂点追加と扇形三角形の設定:
/// 頂点を末尾へ追加し、既存三角形 i 件について (末尾, i+1, i) を書く。
pub fn grid_append_vertex(
    verts: &mut Vec<Vec4>,
    tris: &mut Vec<[u32; 3]>,
    vertex: &Vec4,
    tri_count: usize,
) {
    verts.push(*vertex);
    let last = (verts.len() - 1) as u32;
    for i in 0..tri_count {
        if i < tris.len() {
            tris[i] = [last, i as u32 + 1, i as u32];
        }
    }
}

