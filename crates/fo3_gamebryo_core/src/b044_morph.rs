//! モーフデータの要素読込み、等価判定、保存、破棄。
//!
//! 頂点は 3 成分で保持する。ストリーム操作は名前つきシームとして
//! 記録用の構造体で表す。

/// 3 成分頂点。
pub type MorphVertex = [f32; 3];

/// 要素読込みの記録（ストリームシーム）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ElementReadRecord {
    /// 読み込んだ要素数。
    pub count: usize,
    /// 読み込んだ符号なし値列。
    pub values: Vec<u32>,
}

/// ストリーム文脈から要素列を読み込む。文脈の内側ストリームへ委譲する流れ。
pub fn read_elements(values: &[u32]) -> ElementReadRecord {
    ElementReadRecord { count: values.len(), values: values.to_vec() }
}

/// 単純オブジェクトの初期化。先頭を 0、識別値を設定、浮動小数を 0、末尾を 0 にする。
#[derive(Clone, Debug, PartialEq)]
pub struct SimpleMorphObject {
    /// 先頭フィールド。
    pub field0: u32,
    /// 識別フィールド（既定識別値が入る）。
    pub field1: u32,
    /// 浮動小数フィールド。
    pub field2: f32,
    /// 末尾フィールド。
    pub field3: u32,
}

impl SimpleMorphObject {
    /// 既定識別値を受け取って初期化する。
    pub fn new(default_id: u32) -> Self {
        Self { field0: 0, field1: default_id, field2: 0.0, field3: 0 }
    }
}

/// モーフ対象 1 件。
#[derive(Clone, Debug, PartialEq)]
pub struct MorphTargetData {
    /// 名前。
    pub name: String,
    /// モーフ重み。
    pub weight: f32,
    /// 頂点列。
    pub vertices: Vec<MorphVertex>,
    /// 登録対象の識別値列。
    pub streamable_ids: Vec<u32>,
}

impl MorphTargetData {
    /// 頂点列同士の等価判定。各頂点の 3 成分を順に比べ、
    /// 1 つでも異なれば偽。最後に配列長が一致するかも比べる原典の順序を保つ。
    pub fn vertices_equal(&self, other: &Self, count: usize) -> bool {
        for i in 0..count {
            let b = other.vertices[i];
            let a = self.vertices[i];
            if a[0] != b[0] {
                return false;
            }
            if a[1] != b[1] {
                return false;
            }
            if a[2] != b[2] {
                return false;
            }
        }
        self.vertices.len() == other.vertices.len()
    }
}

/// モーフデータ全体。
#[derive(Clone, Debug, PartialEq)]
pub struct MorphData {
    /// 対象の個数フィールド（件数比較用）。
    pub target_count_field: u32,
    /// 対象ごとの頂点数フィールド。
    pub verts_per_target_field: u32,
    /// 対象列。
    pub targets: Vec<MorphTargetData>,
    /// 相対対象かどうか。
    pub targets_are_relative: bool,
    /// 解放済みかどうか。
    pub released: bool,
}

impl MorphData {
    /// 全対象の登録対象をストリームへ登録する。
    /// 基底登録が失敗したら即座に偽を返し、対象には触れない。
    pub fn register_streamables(&self, base_ok: bool, sink: &mut Vec<u32>) -> bool {
        if !base_ok {
            return false;
        }
        for target in &self.targets {
            sink.extend_from_slice(&target.streamable_ids);
        }
        true
    }

    /// 等価判定。同種判定が偽なら偽。件数・頂点数フィールドが異なれば偽。
    /// フラグが一致する場合だけ各対象の頂点等価を順に確認する。
    pub fn equals(&self, other: &Self, same_kind: bool, flag: u32, other_flag: u32) -> bool {
        if !same_kind {
            return false;
        }
        if self.target_count_field != other.target_count_field {
            return false;
        }
        if self.verts_per_target_field != other.verts_per_target_field {
            return false;
        }
        if flag == other_flag {
            for i in 0..(self.target_count_field as usize) {
                let other_t = other.targets.get(i);
                let this_t = self.targets.get(i);
                match (this_t, other_t) {
                    (Some(t), Some(o)) => {
                        if !t.vertices_equal(o, self.verts_per_target_field as usize) {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
            return true;
        }
        false
    }

    /// バイナリ保存。基底保存の後、対象数・対象ごとの頂点数・相対フラグを書き、
    /// 各対象を頂点数付きで保存する流れを記録として返す。
    pub fn save_binary_record(&self) -> Vec<String> {
        let mut out = vec![
            "base".to_string(),
            format!("num_targets={}", self.targets.len()),
            format!("verts_per_target={}", self.verts_per_target_field),
            format!("relative={}", self.targets_are_relative as u8),
        ];
        for t in &self.targets {
            out.push(format!("target:{}:{}", t.name, self.verts_per_target_field));
        }
        out
    }

    /// ビューア表示用の項目列。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = vec![
            format!("m_uiNumTargets = {}", self.targets.len()),
            format!("m_uiNumVertsPerTarget = {}", self.verts_per_target_field),
            "MorphTargets".to_string(),
        ];
        for t in &self.targets {
            out.push(format!("m_pcName = {}", t.name));
        }
        out
    }

    /// 破棄。対象列を破棄し、基底破棄の後、解放フラグがあれば全体を解放済みにする。
    pub fn destroy(&mut self, free_memory: bool) {
        self.targets.clear();
        if free_memory {
            self.released = true;
        }
    }

    /// リソース解放の記録。全体管理への解放、参照解放で 0 になった場合の削除、
    /// 名前が既定でない場合の解放、の順序を文字列で返す。
    pub fn release_resources_record(&self, name_is_default: bool, ref_release_returns_zero: bool) -> Vec<String> {
        let mut out = vec!["release_main".to_string()];
        if ref_release_returns_zero {
            out.push("delete_ref_item".to_string());
        }
        if !name_is_default {
            out.push("release_name".to_string());
        }
        out
    }

    /// 対象配列の破棄記録。後ろから順に各対象のリソースを解放し、
    /// フラグ 2 なら配列ヘッダも解放対象に含める流れ。
    pub fn destroy_array_record(count: usize, flags: u8) -> Vec<String> {
        let mut out = Vec::new();
        let mut i = count as i32;
        while i > 0 {
            i -= 1;
            out.push(format!("release_target_{i}"));
        }
        if flags & 1 != 0 {
            out.push("release_header".to_string());
        }
        out
    }

    /// 自身の内側（オフセット 4 相当）をストリーム登録するシーム。
    pub fn register_inner_streamable(&self, sink: &mut Vec<u32>) {
        sink.push(self.target_count_field);
    }
}

/// 対象の読込み。版に応じて名前の読み方を切り替え、特定の版範囲では
/// 重みを読み、頂点列を確保して頂点数×3 の浮動小数を読み込む流れを記録する。
pub fn load_morph_target_record(
    nif_version: u32,
    scale_count: usize,
) -> Vec<String> {
    let mut out = Vec::new();
    if nif_version < 0x1401_0001 {
        out.push("read_name_old".to_string());
    } else {
        out.push("read_name_new".to_string());
    }
    if (0x0A01_0068..0x1401_0003).contains(&nif_version) {
        out.push("read_weight".to_string());
    }
    out.push(format!("alloc_vertices={scale_count}"));
    out.push(format!("read_floats={}", scale_count * 3));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str, verts: Vec<MorphVertex>) -> MorphTargetData {
        MorphTargetData { name: name.into(), weight: 0.0, vertices: verts, streamable_ids: vec![1] }
    }

    #[test]
    fn vertices_equal_order() {
        let a = target("a", vec![[1.0, 2.0, 3.0]]);
        let b = target("b", vec![[1.0, 2.0, 9.0]]);
        assert!(!a.vertices_equal(&b, 1));
        let c = target("c", vec![[1.0, 2.0, 3.0]]);
        assert!(a.vertices_equal(&c, 1));
    }

    #[test]
    fn register_and_load() {
        let d = MorphData {
            target_count_field: 1,
            verts_per_target_field: 1,
            targets: vec![target("t", vec![[0.0; 3]])],
            targets_are_relative: true,
            released: false,
        };
        let mut sink = Vec::new();
        assert!(!d.register_streamables(false, &mut sink));
        assert!(sink.is_empty());
        assert!(d.register_streamables(true, &mut sink));
        assert_eq!(sink, vec![1]);
        assert_eq!(
            load_morph_target_record(0x0A01_0068, 2),
            vec!["read_name_old", "read_weight", "alloc_vertices=2", "read_floats=6"]
        );
        assert_eq!(
            load_morph_target_record(0x1401_0001, 1),
            vec!["read_name_new", "read_weight", "alloc_vertices=1", "read_floats=3"]
        );
        assert_eq!(
            load_morph_target_record(0x1401_0003, 1),
            vec!["read_name_new", "alloc_vertices=1", "read_floats=3"]
        );
    }

    #[test]
    fn destroy_array_order() {
        assert_eq!(
            MorphData::destroy_array_record(2, 1),
            vec!["release_target_1", "release_target_0", "release_header"]
        );
        assert_eq!(read_elements(&[4, 5]).count, 2);
        assert_eq!(SimpleMorphObject::new(77).field1, 77);
    }
}
