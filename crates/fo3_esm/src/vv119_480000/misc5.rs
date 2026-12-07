//! ジオメトリ生成とキュー所有者の破棄・走査。正典根拠:
//! vv-117/canon/0049b240.txt, 0049c490.txt, 0049c660.txt。

/// クアッドのメッシュデータ (0049b240 の生成結果)。
pub struct QuadMesh {
    /// 頂点 (4 件)。
    pub vertices: [[f32; 3]; 4],
    /// 法線 (有効な場合のみ)。
    pub normals: Option<[[f32; 3]; 4]>,
    /// 色 (有効な場合のみ、rgba)。
    pub colors: Option<[[f32; 4]; 4]>,
    /// UV (4 件)。
    pub uv: [[f32; 2]; 4],
    /// インデックス (6 件)。
    pub indices: [u16; 6],
    /// メッシュ構築引数 (頂点数, 法線有無, 色有無, 1, 0, 2)。
    pub ctor_args: (u16, bool, bool, u16, i32, u16),
}

/// 確保段階。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllocStage {
    /// 頂点。
    Vertices,
    /// UV。
    Uv,
    /// インデックス。
    Indices,
    /// 法線。
    Normals,
    /// 色。
    Colors,
    /// メッシュ本体。
    Mesh,
}

/// 確保器 (失敗注入と解放記録)。
pub struct QuadAllocator {
    /// 失敗させる段階 (無ければ全て成功)。
    pub fail_at: Option<AllocStage>,
    /// 解放されたバッファの記録。
    pub freed: Vec<AllocStage>,
    /// TLS 文脈の遷移記録 (設定値)。
    pub context_log: Vec<u32>,
}

/// 正典 0049b240: クアッドジオメトリ生成。確保文脈を 0x1d に切り替え
/// (終了時に復帰)、頂点 4 件を (±width*0.5, ±height*0.5, 0) に配置し、
/// インデックスを [0,1,2, 0,2,3] とする。法線指定があれば全頂点に
/// (0,0,1) を入れ、色指定があれば 'fAlpha:Water' 設定 (既定 1.0、
/// 範囲外は 0..1 へ丸める) のアルファで白の色を作る。UV の scale は
/// tiles != 1 のとき (float)tiles、そうでなければ 1.0 で、
/// uv = [(s,0),(0,0),(0,s),(s,s)]。確保に失敗した段階に応じて
/// それまでのバッファを解放して失敗を返す。alpha_setting は設定の
/// 現在値 (呼び出し毎に丸めが書き戻されるため可変参照)。
pub fn build_quad_mesh(
    width: f32,
    height: f32,
    tiles: u32,
    with_normals: bool,
    with_colors: bool,
    alpha_setting: &mut f32,
    alloc: &mut QuadAllocator,
) -> Option<QuadMesh> {
    alloc.context_log.push(0x1d);
    let result = build_quad_inner(width, height, tiles, with_normals, with_colors, alpha_setting, alloc);
    alloc.context_log.push(0);
    result
}

fn build_quad_inner(
    width: f32,
    height: f32,
    tiles: u32,
    with_normals: bool,
    with_colors: bool,
    alpha_setting: &mut f32,
    alloc: &mut QuadAllocator,
) -> Option<QuadMesh> {
    if alloc.fail_at == Some(AllocStage::Vertices) {
        return None;
    }
    let vertices = [
        [width * 0.5, height * 0.5, 0.0],
        [-width * 0.5, height * 0.5, 0.0],
        [-width * 0.5, -height * 0.5, 0.0],
        [width * 0.5, -height * 0.5, 0.0],
    ];
    if alloc.fail_at == Some(AllocStage::Uv) {
        alloc.freed.push(AllocStage::Vertices);
        return None;
    }
    if alloc.fail_at == Some(AllocStage::Indices) {
        alloc.freed.push(AllocStage::Vertices);
        alloc.freed.push(AllocStage::Uv);
        return None;
    }
    let indices = [0u16, 1, 2, 0, 2, 3];
    let normals = if with_normals {
        Some([[0.0, 0.0, 1.0]; 4])
    } else {
        None
    };
    let colors = if with_colors {
        if *alpha_setting > 1.0 {
            *alpha_setting = 1.0;
        } else if *alpha_setting < 0.0 {
            *alpha_setting = 0.0;
        }
        let a = *alpha_setting;
        Some([[1.0, 1.0, 1.0, a]; 4])
    } else {
        None
    };
    let scale = if tiles != 1 { tiles as f32 } else { 1.0 };
    let uv = [[scale, 0.0], [0.0, 0.0], [0.0, scale], [scale, scale]];
    if alloc.fail_at == Some(AllocStage::Mesh) {
        // 正典の解放順: 頂点、法線、UV、インデックス、色。
        alloc.freed.push(AllocStage::Vertices);
        alloc.freed.push(AllocStage::Normals);
        alloc.freed.push(AllocStage::Uv);
        alloc.freed.push(AllocStage::Indices);
        alloc.freed.push(AllocStage::Colors);
        return None;
    }
    Some(QuadMesh {
        vertices,
        normals,
        colors,
        uv,
        indices,
        ctor_args: (4, with_normals, with_colors, 1, 0, 2),
    })
}

/// グローバルリスト (要素除去を持つ)。
pub struct GlobalList {
    /// 要素列。
    pub items: Vec<u32>,
}

impl GlobalList {
    /// 要素を除去する (正典の除去メソッド)。
    pub fn remove(&mut self, item: u32) {
        if let Some(pos) = self.items.iter().position(|x| *x == item) {
            self.items.remove(pos);
        }
    }
}

/// キューノード (要素と次ポインタ)。
pub struct QueueNode {
    /// 要素 (無い場合もある)。
    pub item: Option<u32>,
}

/// 正典 0049c490: デストラクタ。まず自分をグローバルリストから
/// 除去する。次にノード列を先頭から処理する: 先頭ノードに次が
/// 無く要素も無い場合は、そのノードを片付けて (cleanup 記録) 列を
/// 空にする。そうでなければ先頭の要素を処理 (processed へ記録)
/// して先頭ノードを取り除く、を繰り返す。
pub fn queue_owner_destroy(
    global_list: &mut GlobalList,
    self_id: u32,
    nodes: &mut Vec<QueueNode>,
    processed: &mut Vec<u32>,
    cleaned: &mut Vec<bool>,
) {
    global_list.remove(self_id);
    loop {
        if nodes.is_empty() {
            break;
        }
        let has_next = nodes.len() > 1;
        let item = nodes[0].item;
        if !has_next && item.is_none() {
            nodes.remove(0);
            cleaned.push(true);
            break;
        }
        if let Some(it) = item {
            processed.push(it);
        }
        nodes.remove(0);
    }
}

/// 情報 (float フィールドを持つ)。
pub struct QueueInfo {
    /// 浮動小数フィールド (0 かどうかが条件)。
    pub value: f32,
}

/// 参照オブジェクト。
pub struct RefObj {
    /// 適用呼び出しの記録。
    pub apply_calls: Vec<i32>,
}

/// 生成元 (参照オブジェクトを返す)。
pub struct RefSource {
    /// 参照オブジェクト (無い場合もある)。
    pub ref_obj: Option<RefObj>,
}

/// 正典 0049c660: 情報があり、その float 値が 0 でなければ、リスト
/// を辿り (次が無くデータも無いノードで打ち切る)、各生成元の参照
/// オブジェクトがあれば引数で適用を呼ぶ。
pub fn queue_broadcast(info: Option<&QueueInfo>, sources: &mut [Option<RefSource>], param: i32) {
    if let Some(info) = info {
        if info.value != 0.0 {
            let len = sources.len();
            for (idx, source) in sources.iter_mut().enumerate() {
                if source.is_none() && idx + 1 == len {
                    break;
                }
                if let Some(src) = source {
                    if let Some(obj) = src.ref_obj.as_mut() {
                        obj.apply_calls.push(param);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_geometry() {
        let mut alpha = 2.0f32;
        let mut alloc = QuadAllocator { fail_at: None, freed: vec![], context_log: vec![] };
        let m = build_quad_mesh(4.0, 2.0, 3, true, true, &mut alpha, &mut alloc).unwrap();
        assert_eq!(m.vertices[0], [2.0, 1.0, 0.0]);
        assert_eq!(m.vertices[2], [-2.0, -1.0, 0.0]);
        assert_eq!(m.indices, [0, 1, 2, 0, 2, 3]);
        assert_eq!(m.uv[0], [3.0, 0.0]);
        assert_eq!(m.uv[3], [3.0, 3.0]);
        // アルファは 1.0 へ丸められて書き戻される
        assert_eq!(alpha, 1.0);
        assert_eq!(m.colors.unwrap()[0], [1.0, 1.0, 1.0, 1.0]);
        assert_eq!(alloc.context_log, vec![0x1d, 0]);
        // tiles == 1 では scale 1.0
        let mut alpha2 = 0.5f32;
        let mut alloc2 = QuadAllocator { fail_at: None, freed: vec![], context_log: vec![] };
        let m2 = build_quad_mesh(1.0, 1.0, 1, false, false, &mut alpha2, &mut alloc2).unwrap();
        assert_eq!(m2.uv[0], [1.0, 0.0]);
        assert!(m2.normals.is_none());
    }

    #[test]
    fn quad_uv_failure_frees_vertices() {
        let mut alpha = 1.0f32;
        let mut alloc = QuadAllocator {
            fail_at: Some(AllocStage::Uv),
            freed: vec![],
            context_log: vec![],
        };
        assert!(build_quad_mesh(1.0, 1.0, 1, false, false, &mut alpha, &mut alloc).is_none());
        assert_eq!(alloc.freed, vec![AllocStage::Vertices]);
    }

    #[test]
    fn destroy_drains_list() {
        let mut gl = GlobalList { items: vec![1, 42, 3] };
        let mut nodes = vec![
            QueueNode { item: Some(10) },
            QueueNode { item: Some(20) },
            QueueNode { item: None },
        ];
        let mut processed = vec![];
        let mut cleaned = vec![];
        queue_owner_destroy(&mut gl, 42, &mut nodes, &mut processed, &mut cleaned);
        assert_eq!(gl.items, vec![1, 3]);
        assert_eq!(processed, vec![10, 20]);
        assert_eq!(cleaned, vec![true]);
        assert!(nodes.is_empty());
    }

    #[test]
    fn broadcast_gates() {
        let mut sources = vec![
            Some(RefSource { ref_obj: Some(RefObj { apply_calls: vec![] }) }),
            Some(RefSource { ref_obj: None }),
        ];
        queue_broadcast(Some(&QueueInfo { value: 0.0 }), &mut sources, 5);
        assert!(sources[0].as_ref().unwrap().ref_obj.as_ref().unwrap().apply_calls.is_empty());
        queue_broadcast(Some(&QueueInfo { value: 1.0 }), &mut sources, 5);
        assert_eq!(
            sources[0].as_ref().unwrap().ref_obj.as_ref().unwrap().apply_calls,
            vec![5]
        );
        queue_broadcast(None, &mut sources, 5);
    }
}
