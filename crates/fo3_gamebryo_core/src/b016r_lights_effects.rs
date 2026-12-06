//! # 指向性ライトと動的エフェクト
//!
//! 指向性ライトのメンバコピー・生成・ワールド更新・複製、動的エフェクト
//! の等価判定・保存・ビューア文字列・初期化を扱う。基底処理は名前つき
//! シームとして分離し、代入順序と分岐を再現する。

use std::sync::atomic::{AtomicI32, Ordering};

/// RGB 色の三つ組。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorTriple {
    /// 成分0。
    pub c0: f32,
    /// 成分1。
    pub c1: f32,
    /// 成分2。
    pub c2: f32,
}

/// 3次元ベクトル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3Value {
    /// X 成分。
    pub x: f32,
    /// Y 成分。
    pub y: f32,
    /// Z 成分。
    pub z: f32,
}

/// 指向性ライト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DirectionalLight {
    /// ディマー値。
    pub dimmer: f32,
    /// 環境光色。
    pub ambient: ColorTriple,
    /// 拡散光色。
    pub diffuse: ColorTriple,
    /// 鏡面光色。
    pub specular: ColorTriple,
    /// ワールド方向。
    pub world_dir: Vec3Value,
    /// 回転行列由来の方向元（成分ごとの別位置に保持される）。
    pub dir_source: Vec3Value,
    /// 更新カウンタ。
    pub update_counter: i32,
    /// 種別バイト（生成時に 3 が設定される）。
    pub kind_byte: u8,
}

impl DirectionalLight {
    /// メンバをコピーする。基底コピーシームの後、ディマー、環境光、
    /// 拡散光、鏡面光の順にコピーする。
    pub fn copy_member_data(
        &self,
        dest: &mut DirectionalLight,
        base_copy: &mut dyn FnMut(&DirectionalLight, &mut DirectionalLight),
    ) {
        base_copy(self, dest);
        dest.dimmer = self.dimmer;
        dest.ambient = self.ambient;
        dest.diffuse = self.diffuse;
        dest.specular = self.specular;
    }

    /// ワールドデータを更新する。基底更新シームの後、方向元の3成分を
    /// ワールド方向へコピーし、更新カウンタを1つ増やす。
    pub fn update_world_data(&mut self, base_update: &mut dyn FnMut(&mut DirectionalLight)) {
        base_update(self);
        self.world_dir.x = self.dir_source.x;
        self.world_dir.y = self.dir_source.y;
        self.world_dir.z = self.dir_source.z;
        self.update_counter += 1;
    }

    /// 複製する。確保シームで領域を取り、生成処理（ワールド方向
    /// (1,0,0)、種別バイト 3）を行い、メンバコピーの後にワールド方向を
    /// コピーする。確保失敗時は無しを返す。
    pub fn clone_directional_light(
        &self,
        allocate: &mut dyn FnMut() -> Option<DirectionalLight>,
        base_copy: &mut dyn FnMut(&DirectionalLight, &mut DirectionalLight),
    ) -> Option<DirectionalLight> {
        let mut object = allocate()?;
        // 生成処理相当: ワールド方向と種別バイトの初期化。
        object.world_dir = Vec3Value { x: 1.0, y: 0.0, z: 0.0 };
        object.kind_byte = 3;
        self.copy_member_data(&mut object, base_copy);
        object.world_dir = self.world_dir;
        Some(object)
    }
}

/// オブジェクト識別子（0 は無し）。
pub type NodeHandle = u32;

/// 動的エフェクト。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DynamicEffect {
    /// エフェクト有効フラグ。
    pub effect_enabled: bool,
    /// エフェクトカテゴリ（初期値 0xff）。
    pub effect_category: u8,
    /// プッシュ回数。
    pub push_count: u32,
    /// リビジョン識別子（初期値 1）。
    pub rev_id: u32,
    /// 個別識別子（生成時に全体カウンタから割り当てる）。
    pub index: i32,
    /// 対象ノード列（要素はノード識別子、0 は空要素）。
    pub effect_target_nodes: Vec<NodeHandle>,
    /// 影響ノード列。
    pub affected_nodes: Vec<NodeHandle>,
}

/// 動的エフェクトの全体識別子カウンタ。
static EFFECT_INDEX_COUNTER: AtomicI32 = AtomicI32::new(0);

impl DynamicEffect {
    /// 新規生成する。有効フラグ真、カテゴリ 0xff、プッシュ回数 0、
    /// リビジョン 1 で初期化し、全体カウンタを原子的に増やして
    /// 個別識別子に割り当てる。
    pub fn new_effect() -> DynamicEffect {
        let index = EFFECT_INDEX_COUNTER.fetch_add(1, Ordering::SeqCst) + 1;
        DynamicEffect {
            effect_enabled: true,
            effect_category: 0xff,
            push_count: 0,
            rev_id: 1,
            index,
            effect_target_nodes: Vec::new(),
            affected_nodes: Vec::new(),
        }
    }

    /// 等価判定。基底等価シームが偽なら偽。対象ノード列と影響ノード列
    /// について、件数の一致と、要素の有無パターンの一致を順に確認する。
    pub fn is_effect_equal(
        &self,
        other: &DynamicEffect,
        base_equal: &dyn Fn(&DynamicEffect, &DynamicEffect) -> bool,
    ) -> bool {
        if !base_equal(self, other) {
            return false;
        }
        if !node_lists_match(&self.effect_target_nodes, &other.effect_target_nodes) {
            return false;
        }
        if !node_lists_match(&self.affected_nodes, &other.affected_nodes) {
            return false;
        }
        true
    }
}

/// 2つのノード列が、件数と要素の有無パターンで一致するかを確認する。
fn node_lists_match(left: &[NodeHandle], right: &[NodeHandle]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    if !left.is_empty() {
        for i in 0..left.len() {
            let has_left = left[i] != 0;
            let has_right = right[i] != 0;
            if has_left && !has_right {
                return false;
            }
            if !has_left && has_right {
                return false;
            }
        }
    }
    true
}

/// エフェクト保存のシーム。
pub trait EffectSaveSeams {
    /// 基底部分の保存。
    fn save_base(&mut self);
    /// バイト列を書き出す。
    fn write_bytes(&mut self, bytes: &[u8]);
    /// リンク付きオブジェクトを書き出す。
    fn write_linked_object(&mut self, object: NodeHandle);
}

impl DynamicEffect {
    /// ストリームへ保存する。基底保存の後、有効フラグ（1バイト）と
    /// 影響ノード件数（4バイト）を書き出し、件数が 0 より大きい場合は
    /// 影響ノード列を末尾から逆順にたどって各要素を書き出す。
    pub fn save_to_stream(&self, seams: &mut dyn EffectSaveSeams) {
        seams.save_base();
        seams.write_bytes(&[self.effect_enabled as u8]);
        let count = self.affected_nodes.len() as u32;
        seams.write_bytes(&count.to_le_bytes());
        if count > 0 {
            for element in self.affected_nodes.iter().rev() {
                seams.write_linked_object(*element);
            }
        }
    }

    /// ビューア文字列を生成する。基底文字列シームの後、種別名を加え、
    /// 影響件数があれば影響ノードと非影響ノードを順に書式化して加える。
    /// 文字列の蓄積先は呼び出し側の列シームで表す。
    pub fn collect_viewer_strings(
        &self,
        out: &mut Vec<String>,
        base_strings: &mut dyn FnMut(&mut Vec<String>),
        type_name: &str,
        affected: &[String],
        unaffected: &[String],
    ) {
        base_strings(out);
        out.push(type_name.to_string());
        if !affected.is_empty() || !unaffected.is_empty() {
            let mut i = 0usize;
            for node in affected {
                out.push(format!("affected node[{i}]: {node}"));
                i += 1;
            }
            for node in unaffected {
                out.push(format!("unaffected node[{i}]: {node}"));
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_member_data_order_and_fields() {
        let src = DirectionalLight {
            dimmer: 0.5,
            ambient: ColorTriple { c0: 1.0, c1: 2.0, c2: 3.0 },
            ..Default::default()
        };
        let mut dest = DirectionalLight::default();
        let mut noop = |_: &DirectionalLight, _: &mut DirectionalLight| {};
        src.copy_member_data(&mut dest, &mut noop);
        assert_eq!(dest.dimmer, 0.5);
        assert_eq!(dest.ambient.c1, 2.0);
    }

    #[test]
    fn update_world_data_copies_and_counts() {
        let mut light = DirectionalLight {
            dir_source: Vec3Value { x: 4.0, y: 5.0, z: 6.0 },
            ..Default::default()
        };
        let mut noop = |_: &mut DirectionalLight| {};
        light.update_world_data(&mut noop);
        assert_eq!(light.world_dir, Vec3Value { x: 4.0, y: 5.0, z: 6.0 });
        assert_eq!(light.update_counter, 1);
    }

    #[test]
    fn new_effect_defaults_and_unique_index() {
        let a = DynamicEffect::new_effect();
        let b = DynamicEffect::new_effect();
        assert!(a.effect_enabled);
        assert_eq!(a.effect_category, 0xff);
        assert_eq!(a.rev_id, 1);
        assert_eq!(b.index, a.index + 1);
    }

    #[test]
    fn effect_equal_checks_lists() {
        let base = |_: &DynamicEffect, _: &DynamicEffect| true;
        let a = DynamicEffect { affected_nodes: vec![1, 0], ..Default::default() };
        let b = DynamicEffect { affected_nodes: vec![2, 0], ..Default::default() };
        let c = DynamicEffect { affected_nodes: vec![2, 3], ..Default::default() };
        assert!(a.is_effect_equal(&b, &base));
        assert!(!a.is_effect_equal(&c, &base));
    }
}
