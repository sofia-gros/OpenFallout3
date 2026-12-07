//! ボルト（稲妻）効果が使う共有形状の生成・キャッシュ、スポーン、
//! および参照カウンタの解放を担うモジュール。
//!
//! 共有形状は単位四角形を横に並べた帯状ジオメトリで、一度だけ生成して
//! キャッシュし、スポーン時はその複製をノードへ取り付ける。生成個数と
//! スポーン個数はモジュール全体で共有するカウンタで数える。

use crate::geometry_data::compute_bounding_sphere;
use crate::{NiBound, Vec3};

/// セグメント数の基礎値。
const SEGMENT_BASE: u32 = 0x4b;
/// 描画レベルが 2 以上のときに加わるセグメント数。
const SEGMENT_HIGH_LEVEL_BONUS: u32 = 0xa0;
/// 共有形状のバウンド半径として強制される値。
const BOLT_BOUND_RADIUS: f32 = 2048.0;
/// プロパティ検索と項目問い合わせで使う種別キー。
const PROPERTY_LOOKUP_TYPE: u32 = 3;
/// ボルト用シェーダプロパティの種別コード。
const SHADER_TYPE_CODE: u32 = 0xe;

/// ボルト用シェーダプロパティ。種別コードと、セットアップ呼び出しを
/// 受けた形状の記録を持つ。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltShaderProperty {
    /// プロパティリスト内での検索キー。
    pub list_type: u32,
    /// 種別コード。スポーン側でシェーダ種別コードと比較される。
    pub type_code: u32,
    /// セットアップ呼び出しを受けた形状の通し番号（呼び出し順）。
    pub setup_targets: Vec<u32>,
}

impl BoltShaderProperty {
    /// ボルト用プロパティを生成する。検索キーと種別コードはこの
    /// プロパティ種別自体の構築で決まる値である。
    pub fn new_bolt() -> Self {
        Self {
            list_type: PROPERTY_LOOKUP_TYPE,
            type_code: SHADER_TYPE_CODE,
            setup_targets: Vec::new(),
        }
    }
}

/// 追加ジオメトリデータに対するストリーム設定呼び出しの引数記録。
/// 呼び出し順は、単一引数の設定、ストリーム追加、レイアウト設定の順。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltStreamSetup {
    /// 最初の設定呼び出しの単一引数。
    pub configure_arg: u32,
    /// ストリーム追加の対象ストリーム番号。
    pub stream_index: u32,
    /// ストリーム追加が共有テーブルを使うかどうか。
    pub stream_uses_shared_table: bool,
    /// ストリーム追加のバイト数。
    pub stream_size: u32,
    /// ストリーム追加の末尾引数。
    pub stream_arg: u32,
    /// レイアウト設定呼び出しの引数列（7 個）。
    pub layout_args: [u32; 7],
}

/// 共有形状に付随する追加ジオメトリデータ。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltAdditionalData {
    /// 対象の頂点数。
    pub vertex_count: u16,
    /// 構築時に渡されたストリーム容量。
    pub stream_capacity: u32,
    /// ストリーム設定呼び出しの記録。
    pub setup: BoltStreamSetup,
}

/// ボルト共有形状のジオメトリデータ。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltGeometryData {
    /// 頂点数。
    pub vertex_count: u16,
    /// 頂点列。
    pub vertices: Vec<[f32; 3]>,
    /// 三角形数。
    pub triangle_count: u16,
    /// インデックス列（三角形あたり 3 個の平坦な列）。
    pub indices: Vec<u16>,
    /// バウンディングスフィア。
    pub bound: NiBound,
    /// 追加ジオメトリデータ。
    pub additional: Option<BoltAdditionalData>,
}

/// ボルト形状。キャッシュされる共有形状と、その複製の両方を表す。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltShape {
    /// 形状の通し番号。
    pub serial: u32,
    /// ジオメトリデータ。
    pub geometry: BoltGeometryData,
    /// プロパティリスト（付着順）。
    pub properties: Vec<BoltShaderProperty>,
    /// スポーン直後の初期化呼び出しの引数対の記録。
    pub init_calls: Vec<(i32, i32)>,
}

impl BoltShape {
    /// 形状を複製する。ジオメトリとプロパティは複製され、初期化
    /// 呼び出しの記録は空で始まる。
    pub fn clone_shape(&self, serial: u32) -> BoltShape {
        BoltShape {
            serial,
            geometry: self.geometry.clone(),
            properties: self.properties.clone(),
            init_calls: Vec::new(),
        }
    }

    /// 検索キーに一致する最初のプロパティを返す。
    pub fn get_property(&self, list_type: u32) -> Option<&BoltShaderProperty> {
        self.properties.iter().find(|p| p.list_type == list_type)
    }

    /// 検索キーに一致する最初のプロパティを可変で返す。
    pub fn get_property_mut(&mut self, list_type: u32) -> Option<&mut BoltShaderProperty> {
        self.properties.iter_mut().find(|p| p.list_type == list_type)
    }
}

/// ボルトモジュール全体で共有する状態。キャッシュ済み共有形状、
/// セグメント数のキャッシュ、生存カウンタ、スポーンカウンタを持つ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoltGlobals {
    /// セグメント数のキャッシュ。0 は未確定を表す。
    pub segment_count: u32,
    /// キャッシュ済み共有形状。
    pub cached_shape: Option<BoltShape>,
    /// 生存カウンタ。0 以下への減算でキャッシュが解放される。
    pub live_count: i32,
    /// スポーン成功回数のカウンタ。
    pub spawn_count: i32,
    /// 次に割り当てる形状の通し番号。
    pub next_serial: u32,
}

impl BoltGlobals {
    /// 空の共有状態を作る。
    pub fn new() -> Self {
        Self::default()
    }

    fn alloc_serial(&mut self) -> u32 {
        let serial = self.next_serial;
        self.next_serial = self.next_serial.wrapping_add(1);
        serial
    }
}

/// セグメント数を返す。未確定なら描画レベルから決めてキャッシュする:
/// レベル 2 未満では基礎値のみ、2 以上ではボーナスが加わる。
pub fn bolt_segment_count(globals: &mut BoltGlobals, renderer_level: i32) -> u32 {
    if globals.segment_count == 0 {
        let bonus = if renderer_level < 2 {
            0
        } else {
            SEGMENT_HIGH_LEVEL_BONUS
        };
        globals.segment_count = bonus + SEGMENT_BASE;
    }
    globals.segment_count
}

/// 共有形状を返す。キャッシュがあればそれを返し、無ければ単位四角形の
/// 帯を生成してキャッシュする。セグメント数が 0 のときは生成しない。
///
/// 四角形は 1 個あたり頂点 4 個・三角形 2 個で、頂点は
/// (-1,-1,0), (1,-1,0), (1,1,0), (-1,1,0)、インデックスは
/// (0,1,2), (3,0,2) の繰り返し。バウンドはモデルバウンドの中心を
/// 保ったまま半径だけ強制値に置き換える。ボルト用プロパティを
/// 1 個付着させてからキャッシュする。
pub fn get_or_create_bolt_shape(
    globals: &mut BoltGlobals,
    renderer_level: i32,
    segments_per_bolt: i32,
) -> Option<BoltShape> {
    if let Some(shape) = &globals.cached_shape {
        return Some(shape.clone());
    }
    let segments = bolt_segment_count(globals, renderer_level);
    if segments == 0 {
        return None;
    }
    let total = (segments_per_bolt as u32).wrapping_mul(segments);
    let triangle_count = total.wrapping_add(total) as u16;
    let vertex_count = total.wrapping_mul(4) as u16;

    let mut vertices = vec![[0.0f32; 3]; vertex_count as usize];
    let mut indices = vec![0u16; triangle_count as usize * 3];
    if total > 0 {
        let z = 0.0f32;
        let corners = [
            [-1.0f32, -1.0f32, z],
            [1.0f32, -1.0f32, z],
            [1.0f32, 1.0f32, z],
            [-1.0f32, 1.0f32, z],
        ];
        for i in 0..total {
            let base = i.wrapping_mul(4);
            let v = base as usize;
            vertices[v] = corners[0];
            vertices[v + 1] = corners[1];
            vertices[v + 2] = corners[2];
            vertices[v + 3] = corners[3];
            let n = (i.wrapping_mul(6)) as usize;
            indices[n] = base as u16;
            indices[n + 1] = base.wrapping_add(1) as u16;
            indices[n + 2] = base.wrapping_add(2) as u16;
            indices[n + 3] = base.wrapping_add(3) as u16;
            indices[n + 4] = base as u16;
            indices[n + 5] = base.wrapping_add(2) as u16;
        }
    }

    let additional = BoltAdditionalData {
        vertex_count,
        stream_capacity: 1,
        setup: BoltStreamSetup {
            configure_arg: 1,
            stream_index: 0,
            stream_uses_shared_table: true,
            stream_size: (vertex_count as u32).wrapping_mul(4),
            stream_arg: 1,
            layout_args: [0, 0, 0, 1, vertex_count as u32, 4, 4],
        },
    };

    let points: Vec<Vec3> = vertices.iter().map(|v| Vec3::new(v[0], v[1], v[2])).collect();
    let model_bound = compute_bounding_sphere(&points);
    let geometry = BoltGeometryData {
        vertex_count,
        vertices,
        triangle_count,
        indices,
        bound: NiBound {
            center: model_bound.center,
            radius: BOLT_BOUND_RADIUS,
        },
        additional: Some(additional),
    };

    let serial = globals.alloc_serial();
    let shape = BoltShape {
        serial,
        geometry,
        properties: vec![BoltShaderProperty::new_bolt()],
        init_calls: Vec::new(),
    };
    globals.cached_shape = Some(shape.clone());
    Some(shape)
}

/// ノードの子スロット列。空きスロットは `None` で保持する。
pub type BoltChildSlots = Vec<Option<usize>>;

/// 共有形状の複製をノードへスポーンする。複製を最初の空き子スロットへ
/// 取り付け、初期化呼び出しを行い、複製のシェーダプロパティがあれば
/// スポーンカウンタを増やしてそのプロパティにセットアップ呼び出しを
/// 行う。成功時はそのプロパティの複製を返す。
///
/// `arena` は生成済み形状の保管列で、戻り値と子スロットはその添字を
/// 指す。ノードが無い場合と共有形状が生成できない場合は何もしない。
pub fn spawn_bolt_shape(
    globals: &mut BoltGlobals,
    renderer_level: i32,
    segments_per_bolt: i32,
    node_children: Option<&mut BoltChildSlots>,
    arena: &mut Vec<BoltShape>,
) -> Option<BoltShaderProperty> {
    let children = node_children?;
    let source = get_or_create_bolt_shape(globals, renderer_level, segments_per_bolt)?;
    let serial = globals.alloc_serial();
    let clone = source.clone_shape(serial);
    arena.push(clone);
    let clone_index = arena.len() - 1;

    match children.iter().position(|slot| slot.is_none()) {
        Some(slot) => children[slot] = Some(clone_index),
        None => children.push(Some(clone_index)),
    }
    arena[clone_index].init_calls.push((0, 0));

    let is_shader = match arena[clone_index].get_property(PROPERTY_LOOKUP_TYPE) {
        Some(property) => property.type_code == SHADER_TYPE_CODE,
        None => false,
    };
    if !is_shader {
        return None;
    }
    let _ = get_or_create_bolt_shape(globals, renderer_level, segments_per_bolt);
    globals.spawn_count = globals.spawn_count.wrapping_add(1);
    let property = arena[clone_index]
        .get_property_mut(PROPERTY_LOOKUP_TYPE)
        .expect("property presence checked above");
    property.setup_targets.push(serial);
    Some(property.clone())
}

/// 項目の種別問い合わせ結果。同一性トークンと種別コードを持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoltQueryResult {
    /// 結果オブジェクトの同一性トークン。
    pub identity: u32,
    /// 種別コード。
    pub type_code: u32,
}

/// 所有者の項目。種別キーで問い合わせた結果を保持する。
#[derive(Clone, Debug, PartialEq)]
pub struct BoltListItem {
    /// 種別キーでの問い合わせ結果。無い場合は `None`。
    pub query_result: Option<BoltQueryResult>,
}

impl BoltListItem {
    /// 種別キーでこの項目へ問い合わせを行い、保持している結果を返す。
    pub fn query_by_type(&self, _key: u32) -> Option<BoltQueryResult> {
        self.query_result
    }
}

/// 解放走査中に行われる外部呼び出しの記録（発生順）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoltReleaseCall {
    /// 項目への種別問い合わせ呼び出し（項目添字・引数）。
    TypeQuery { index: u32, key: u32 },
    /// 所有者へのスロット呼び出し（項目添字）。
    SlotCallback { index: u32 },
}

/// 項目列の所有者。スロット呼び出しの記録を持つ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoltListOwner {
    /// 項目列。空の項目は `None`。
    pub items: Vec<Option<BoltListItem>>,
    /// スロット呼び出しを受けた項目添字（呼び出し順）。
    pub slot_calls: Vec<u32>,
    /// 外部呼び出しの記録（発生順。問い合わせとスロット呼び出しの交互順序を保持）。
    pub call_trace: Vec<BoltReleaseCall>,
}

/// 所有者の項目を走査し、項目ごとに種別キーで問い合わせを行って、
/// 種別コードがシェーダ種別と一致し、かつ対象結果と同一のものについて
/// スロット呼び出しを行う（問い合わせとスロット呼び出しは発生順に記録）。その後で
/// 生存カウンタを 1 減らし、0 以下になったらキャッシュ済み共有形状を
/// 解放してカウンタを 0 に戻す。所有者か対象結果が無い場合は
/// カウンタを含め何も変更しない。
pub fn release_matching_bolts(
    globals: &mut BoltGlobals,
    owner: Option<&mut BoltListOwner>,
    wanted: Option<&BoltQueryResult>,
) {
    let (owner, wanted) = match (owner, wanted) {
        (Some(owner), Some(wanted)) => (owner, wanted),
        _ => return,
    };
    let count = owner.items.len() as u32;
    for i in 0..count {
        let present = owner.items[i as usize].is_some();
        let result = match &owner.items[i as usize] {
            Some(item) => item.query_by_type(PROPERTY_LOOKUP_TYPE),
            None => None,
        };
        if present {
            let call = BoltReleaseCall::TypeQuery { index: i, key: PROPERTY_LOOKUP_TYPE };
            owner.call_trace.push(call);
        }
        let matched = match result {
            Some(r) if r.type_code == SHADER_TYPE_CODE => Some(r),
            _ => None,
        };
        if let Some(v) = matched {
            if v.identity == wanted.identity {
                owner.slot_calls.push(i);
                owner.call_trace.push(BoltReleaseCall::SlotCallback { index: i });
            }
        }
    }
    globals.live_count = globals.live_count.wrapping_sub(1);
    if globals.live_count > 0 {
        return;
    }
    if globals.cached_shape.is_some() {
        globals.cached_shape = None;
    }
    globals.live_count = 0;
}
#[cfg(test)]
mod tests;
