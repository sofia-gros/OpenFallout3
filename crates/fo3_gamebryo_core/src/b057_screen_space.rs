//! 旧スクリーンスペース形状まわりの下書き。
//!
//! 要素コレクションの参照数え、画面ポリゴンの等価判定、保存・読込の
//! バイト列順序を、台帳トレースの計算順序どおりに実装する。

/// 参照カウントを持つ要素。
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenElement {
    /// 参照数。
    pub ref_count: i32,
    /// 解放処理が呼ばれた回数。
    pub release_calls: u32,
}
impl ScreenElement {
    /// 参照数 0 で作る（代入時に配列側の保持として増える）。
    pub fn new() -> Self {
        Self { ref_count: 0, release_calls: 0 }
    }
}
impl Default for ScreenElement {
    fn default() -> Self {
        Self::new()
    }
}

/// 要素コレクション（サイズと非空要素数の数えを持つ）。
#[derive(Clone, Debug, Default)]
pub struct ElementCollection {
    /// スロット列。
    pub data: Vec<Option<ScreenElement>>,
    /// 有効サイズ。
    pub size: u16,
    /// 非空スロット数。
    pub extra: u16,
    /// 遅延初期化済みかどうか（静的ヌル要素の初期化）。
    pub null_initialized: bool,
}

#[allow(unused_assignments)]
fn assign_core(c: &mut ElementCollection, index: usize, new: Option<ScreenElement>) {
    if index >= c.size as usize {
        c.size = (index + 1) as u16;
        if new.is_some() {
            c.extra += 1;
        }
    } else if new.is_some() {
        if c.data.get(index).cloned().flatten().is_none() {
            c.extra += 1;
        }
    } else if c.data.get(index).cloned().flatten().is_some() {
        c.extra -= 1;
    }
    if c.data.len() <= index {
        c.data.resize(index + 1, None);
    }
    let cur = c.data[index].clone();
    if cur != new {
        if let Some(mut old) = c.data[index].take() {
            old.ref_count -= 1;
            if old.ref_count == 0 {
                old.release_calls += 1;
            }
        }
        if let Some(mut n) = new {
            n.ref_count += 1;
            c.data[index] = Some(n);
        }
    }
}

/// 要素を代入する（静的ヌルの遅延初期化つき）。
pub fn assign_element(c: &mut ElementCollection, index: usize, new: Option<ScreenElement>) {
    if !c.null_initialized {
        c.null_initialized = true;
    }
    assign_core(c, index, new);
}

/// 要素を代入する（静的ヌルを事前に用意する版。計算は代入本体と同じ）。
pub fn assign_element_prepared(c: &mut ElementCollection, index: usize, new: Option<ScreenElement>) {
    assign_core(c, index, new);
}

/// 全スロットを解放してサイズと非空数を 0 にする。解放された要素数を返す。
pub fn clear_collection(c: &mut ElementCollection) -> usize {
    let mut released = 0usize;
    let n = c.size as usize;
    for slot in c.data.iter_mut().take(n) {
        if let Some(mut e) = slot.take() {
            e.ref_count -= 1;
            if e.ref_count == 0 {
                released += 1;
            }
        }
    }
    c.size = 0;
    c.extra = 0;
    released
}

/// データストリーム要素。
#[derive(Clone, Debug, Default)]
pub struct DataStreamEntry {
    /// バイトサイズ。
    pub size: u32,
    /// リソース（コピー済みバッファまたは外部データ）。
    pub resource: Option<Vec<u8>>,
    /// 小規模所有者フラグ。
    pub small_owner: bool,
    /// コピー済みフラグ。
    pub copied: bool,
    /// バッファ解放シームが呼ばれた回数。
    pub release_calls: u32,
}

/// データストリーム所有者。
#[derive(Clone, Debug, Default)]
pub struct DataStreamOwner {
    /// ストリーム列。
    pub streams: Vec<Option<DataStreamEntry>>,
    /// 頂点数。
    pub vertex_count: u16,
    /// ストリーム生成シームが成功するかどうか。
    pub can_create: bool,
}

/// ストリームへデータを設定する。生成できない場合は false。
pub fn set_stream_data(
    o: &mut DataStreamOwner,
    index: usize,
    data: Option<&[u8]>,
    size: u32,
    copy: bool,
) -> bool {
    let mut entry = if index < o.streams.len() { o.streams[index].take() } else { None };
    if entry.is_none() {
        if !o.can_create {
            return false;
        }
        entry = Some(DataStreamEntry::default());
    }
    let e = entry.as_mut().unwrap();
    if e.size != size {
        e.release_calls += 1;
        e.resource = None;
    }
    if e.resource.is_none() {
        let mut effective: Option<Vec<u8>> = data.map(|d| d.to_vec());
        if copy {
            e.small_owner = o.vertex_count < 0x40;
            effective = Some(data.map(|d| d.to_vec()).unwrap_or_default());
        }
        e.size = size;
        e.resource = effective;
    }
    if o.streams.len() <= index {
        o.streams.resize(index + 1, None);
    }
    e.copied = copy;
    o.streams[index] = entry;
    true
}

/// 画面ポリゴン。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScreenPolygon {
    /// 頂点列。
    pub vertices: Vec<[f32; 2]>,
    /// テクスチャ座標列。
    pub texture: Option<Vec<[f32; 2]>>,
    /// 色列。
    pub color: Option<Vec<[f32; 4]>>,
    /// プロパティ 7 件。
    pub properties: [i32; 7],
}

/// コピー構築する。プロパティは一度 0 で埋めてから全体をコピーするため結果はコピー元と等しい。
pub fn copy_screen_polygon(other: &ScreenPolygon) -> ScreenPolygon {
    let mut p = ScreenPolygon::default();
    p.properties = [0; 7];
    p.vertices = other.vertices.clone();
    p.texture = other.texture.clone();
    p.color = other.color.clone();
    p.properties = other.properties;
    p
}

/// プロパティ群のストリーム登録。基本登録が失敗したら None、
/// 成功したら登録できた件数（7 件を順に試す）。
pub fn register_property_streamables(base_ok: bool, props: &[bool; 7]) -> Option<usize> {
    if !base_ok {
        return None;
    }
    let mut count = 0usize;
    for present in props.iter() {
        if *present {
            count += 1;
        }
    }
    Some(count)
}

/// 子リンクをたどる。基本処理 1 回のあと A 列、B 列の順に非空の子をリンクし、
/// （基本処理回数, リンクした子数）を返す。
pub fn link_children(a: &[Option<bool>], b: &[Option<bool>]) -> (usize, usize) {
    let mut linked = 0usize;
    for p in a.iter().chain(b.iter()) {
        if p.is_some() {
            linked += 1;
        }
    }
    (1, linked)
}

/// 形状要素（等価判定用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeomElement {
    /// ポリゴン数。
    pub polygons: u16,
    /// 頂点数。
    pub vertices: u16,
    /// 頂点列（ポリゴン数分）。
    pub vertex: Vec<[f32; 2]>,
    /// 色列（ポリゴン数分）。
    pub color: Vec<[f32; 4]>,
    /// テクスチャ列（ポリゴン数×頂点数分）。
    pub texture: Vec<[f32; 2]>,
}

/// 形状データ（等価判定用）。
#[derive(Clone, Debug, Default)]
pub struct GeomData {
    /// 基本等価シームの結果。
    pub base_equal: bool,
    /// フラグバイト。
    pub flag58: u8,
    /// 要素列。
    pub elements: Vec<Option<GeomElement>>,
    /// 予備カウント。
    pub count6a: u16,
}

/// 形状データの等価判定。要素ごとの頂点・色・テクスチャを順に比べる。
pub fn geom_is_equal(a: &GeomData, other: &GeomData) -> bool {
    if !a.base_equal {
        return false;
    }
    if other.flag58 != a.flag58 {
        return false;
    }
    if other.elements.len() != a.elements.len() {
        return false;
    }
    if other.count6a != a.count6a {
        return false;
    }
    for i in 0..other.elements.len() {
        match (&other.elements[i], &a.elements[i]) {
            (Some(_), None) => return false,
            (Some(x), Some(y)) => {
                if x.polygons != y.polygons || x.vertices != y.vertices {
                    return false;
                }
                for j in 0..x.polygons as usize {
                    if x.vertex[j] != y.vertex[j] {
                        return false;
                    }
                    if x.color[j] != y.color[j] {
                        return false;
                    }
                    for k in 0..x.vertices as usize {
                        if x.texture[j * x.vertices as usize + k]
                            != y.texture[j * y.vertices as usize + k]
                        {
                            return false;
                        }
                    }
                }
            }
            (None, Some(_)) => return false,
            (None, None) => {}
        }
    }
    true
}

/// プロパティ参照（種類番号と参照数を持つ）。
#[derive(Clone, Debug, PartialEq)]
pub struct PropItem {
    /// 種類（0..=7 が対象）。
    pub kind: u32,
    /// 参照数。
    pub ref_count: i32,
    /// 参照を手放した回数。
    pub dec_calls: u32,
}

/// 送信元からプロパティを取り込んで種類別スロットへ入れる。
/// 送信元は先に基本取り込みシームを 1 回呼び、件数分だけ逆順に数えながら
/// 先頭から取り出す。対象外の種類は飛ばす。
pub fn add_props_from_source(slots: &mut [Option<PropItem>; 8], source: Vec<PropItem>) -> usize {
    let mut base_calls = 1usize;
    let mut n = source.len();
    if n == 0 {
        return base_calls;
    }
    let mut iter = source.into_iter();
    loop {
        n -= 1;
        let item = iter.next().unwrap();
        if item.kind <= 7 {
            let slot = &mut slots[item.kind as usize];
            if slot.as_ref() != Some(&item) {
                if let Some(old) = slot.as_mut() {
                    old.dec_calls += 1;
                }
                let mut it = item;
                it.ref_count += 1;
                *slot = Some(it);
            }
        }
        base_calls += 0;
        if n == 0 {
            break;
        }
    }
    base_calls
}

/// ポリゴンの等価判定（画面ポリゴン同士）。
pub fn polygon_is_equal(a: &ScreenPolygon, b: &ScreenPolygon, same_type: bool) -> bool {
    if !same_type {
        return false;
    }
    if a.vertices.len() != b.vertices.len() {
        return false;
    }
    for i in 0..a.vertices.len() {
        if a.vertices[i] != b.vertices[i] {
            return false;
        }
    }
    match (&a.texture, &b.texture) {
        (Some(_), None) | (None, Some(_)) => return false,
        (Some(x), Some(y)) => {
            for i in 0..a.vertices.len() {
                if x[i] != y[i] {
                    return false;
                }
            }
        }
        _ => {}
    }
    match (&a.color, &b.color) {
        (Some(_), None) | (None, Some(_)) => return false,
        (Some(x), Some(y)) => {
            for i in 0..a.vertices.len() {
                if x[i] != y[i] {
                    return false;
                }
            }
        }
        _ => {}
    }
    for i in 0..7 {
        if a.properties[i] != b.properties[i] {
            return false;
        }
    }
    true
}

/// 要素代入の中核（他モジュールからの利用用）。
pub fn assign_core_pub(c: &mut ElementCollection, index: usize, new: Option<ScreenElement>) {
    assign_core(c, index, new);
}
