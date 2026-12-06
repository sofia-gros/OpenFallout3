//! 血しぶきシェーダと照明プロパティの描画パス構築まわりの下書き。
//!
//! いずれも「画面に出る定数・パス選択」の計算であり、描画内部そのもの
//! ではないため移植対象として扱う。未モデル化の呼び出し先は名前つき
//! シーム（クロージャ引数）として明示し、呼び出し順序は原典の計算
//! トレースどおりに保つ。

/// 3 成分の点・色を表す最小モデル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Point3 {
    /// 成分ごとの減算。
    pub fn sub(self, other: Point3) -> Point3 {
        Point3 {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }
    /// 大きさ（ユークリッド長）。
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    /// 正規化する。長さ 0 の場合はそのまま返す。
    pub fn normalized(self) -> Point3 {
        let len = self.length();
        if len == 0.0 {
            self
        } else {
            Point3 {
                x: self.x / len,
                y: self.y / len,
                z: self.z / len,
            }
        }
    }
    /// 内積。
    pub fn dot(self, other: Point3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

/// 血しぶき計算で使うカメラの読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct SplatterCamera {
    /// カメラのワールド平行移動。
    pub world_translate: Point3,
    /// カメラ行列の第 1 列（m00, m10, m20）から作る方向点。
    pub basis_direction: Point3,
}

/// 血しぶきシェーダが書き込むグローバル状態のモデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct SplatterGlobals {
    /// 距離係数（最初に 0.0 へ戻される）。
    pub distance_factor: f32,
    /// 結果の 4 成分（x, y, z, w）。
    pub result: [f32; 4],
}

/// カメラから血しぶきの画面座標状態を更新する。
///
/// 手順: 距離係数を 0 に戻す → シーングラフへのレイ照会（シーム）が
/// ヒットしたら、ヒット点とカメラ位置の差分・方向の両方を正規化して
/// 内積を距離係数とする → ヒット点を画面へ射影（シーム）できたら
/// x/y を 0..1 にクランプして (-1..1) へ写し、w は 0.1 固定で結果へ
/// 書く。射影できない場合とヒットしない場合は (0, 0, 0, 0.1)。
pub fn update_splatter_from_camera<Pick, Project>(
    globals: &mut SplatterGlobals,
    camera: &SplatterCamera,
    pick: Pick,
    project: Project,
) where
    Pick: FnOnce(Point3, Point3) -> Option<Point3>,
    Project: FnOnce(Point3) -> Option<(f32, f32, f32)>,
{
    globals.distance_factor = 0.0;
    let hit = pick(camera.world_translate, camera.basis_direction);
    let Some(hit) = hit else {
        globals.result = [0.0, 0.0, 0.0, 0.1];
        return;
    };
    let world_position = camera.basis_direction;
    let delta = hit.sub(camera.world_translate);
    let world_n = world_position.normalized();
    let delta_n = delta.normalized();
    globals.distance_factor = delta_n.dot(world_n);
    match project(hit) {
        Some((mut fx, mut fy, fz)) => {
            if fx < 0.0 {
                fx = 0.0;
            } else if fx > 1.0 {
                fx = 1.0;
            }
            if fy < 0.0 {
                fy = 0.0;
            } else if fy > 1.0 {
                fy = 1.0;
            }
            globals.result = [fx * 2.0 - 1.0, 2.0 * fy - 1.0, fz, 0.1];
        }
        None => {
            globals.result = [0.0, 0.0, 0.0, 0.1];
        }
    }
}

/// パス番号に応じて有効な描画パスオブジェクトを選ぶ。
///
/// パス 0x2f0 のときはスロット 1、パス 0x2f1 のときはスロット 0 の
/// オブジェクトが有効になる（添字が入れ替わるのが原典の並び）。
/// それ以外のパスでは変更しない（None を返す）。
pub fn select_splatter_render_pass<T: Copy>(pass: u32, pass_objects: [Option<T>; 2]) -> Option<T> {
    match pass {
        0x2f0 => pass_objects[1],
        0x2f1 => pass_objects[0],
        _ => None,
    }
}

/// パス内アイテムへ値を流し込む際の記録シーム。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PassItemOp {
    /// アイテムの値スロットへ u32 を書く（対象アイテム番号つき）。
    SetItemValue {
        /// 対象アイテムの添字。
        item: usize,
        /// 書く値。
        value: u32,
    },
    /// アイテムへペア状態を適用する（値トークンつき）。
    ApplyPair {
        /// 対象アイテムの添字。
        item: usize,
        /// 適用する値トークン。
        value: usize,
    },
    /// 末尾の後処理呼び出し。
    Finish,
}

/// パスアイテム初期化の入力モデル。
#[derive(Debug, Clone, Copy)]
pub struct PassItemsInput {
    /// 現在のパス識別子（0x2f0 / 0x2f1 で分岐）。
    pub current_pass_id: u32,
    /// サブ側の値配列（添字 0, 1 を使用）。
    pub sub_values: [u32; 2],
    /// フォールバック値（テクスチャ照会が失敗したときに使う）。
    pub fallback_value: u32,
}

/// パスのアイテム群を初期化する。
///
/// パス 0x2f1: 2 アイテムとも sub 値＋ペア適用。
/// パス 0x2f0: 1 つ目は sub 値、2 つ目はテクスチャ照会シームの結果
/// （失敗したらフォールバック値）。どちらの分岐でも最後に後処理。
/// `value_source` は呼び出しごとに 1 回ずつ値を返すシーム、
/// `texture_query` は 2 つ目のアイテム専用の照会シーム。
pub fn init_pass_items<ValueSource, TextureQuery, Sink>(
    input: &PassItemsInput,
    mut value_source: ValueSource,
    texture_query: TextureQuery,
    sink: &mut Sink,
) where
    ValueSource: FnMut() -> usize,
    TextureQuery: FnOnce() -> Option<u32>,
    Sink: FnMut(PassItemOp),
{
    if input.current_pass_id == 0x2f1 {
        for i in 0..2 {
            sink(PassItemOp::SetItemValue {
                item: i,
                value: input.sub_values[i],
            });
            let value = value_source();
            sink(PassItemOp::ApplyPair { item: i, value });
        }
    } else if input.current_pass_id == 0x2f0 {
        sink(PassItemOp::SetItemValue {
            item: 0,
            value: input.sub_values[0],
        });
        let value0 = value_source();
        sink(PassItemOp::ApplyPair {
            item: 0,
            value: value0,
        });
        let second = match texture_query() {
            Some(v) => v,
            None => input.fallback_value,
        };
        sink(PassItemOp::SetItemValue {
            item: 1,
            value: second,
        });
        let value1 = value_source();
        sink(PassItemOp::ApplyPair {
            item: 1,
            value: value1,
        });
    }
    sink(PassItemOp::Finish);
}

/// 血しぶきシェーダ適用の入力モデル。
#[derive(Debug, Clone, Copy)]
pub struct BloodShaderInput {
    /// 入力オブジェクトの値。
    pub input_value: f32,
    /// 入力オブジェクトの倍率。
    pub input_scale: f32,
    /// 全体倍率その 1。
    pub scale_a: f32,
    /// 全体倍率その 2（パス 0x2f0 のときだけ追加で掛かる）。
    pub scale_b: f32,
    /// 現在のパス識別子。
    pub current_pass_id: u32,
    /// 距離係数（パス 0x2f0 のときだけ使う）。
    pub distance_factor: f32,
    /// ピクセル側定数マップが存在するか。
    pub has_pixel_map: bool,
    /// 頂点側定数マップが存在するか。
    pub has_vertex_map: bool,
    /// 有効パスのピクセルシェーダが存在するか。
    pub has_pixel_shader: bool,
    /// 有効パスの頂点シェーダが存在するか。
    pub has_vertex_shader: bool,
}

/// 定数マップ適用の記録。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstantMapKind {
    /// ピクセル側。
    Pixel,
    /// 頂点側。
    Vertex,
}

/// 血しぶきシェーダを適用し、書き込まれる定数値を返す。
///
/// 定数 = 入力値 × 入力倍率 × 全体倍率その 1。パス 0x2f0 のときは
/// さらに 距離係数 × 全体倍率その 2 を掛ける。その後、ピクセル側・
/// 頂点側の順に「マップがあり、対応シェーダがある」場合だけ適用
/// シームを呼ぶ。ジオメトリ取得とレンダラ呼び出しは呼び出し側の
/// シーム前提とし、ここでは定数計算と適用順序を担う。
pub fn apply_blood_shader<Sink>(input: &BloodShaderInput, sink: &mut Sink) -> f32
where
    Sink: FnMut(ConstantMapKind),
{
    let mut value = input.input_value * input.input_scale;
    value *= input.scale_a;
    if input.current_pass_id == 0x2f0 {
        value = input.distance_factor * input.scale_b * value;
    }
    if input.has_pixel_map && input.has_pixel_shader {
        sink(ConstantMapKind::Pixel);
    }
    if input.has_vertex_map && input.has_vertex_shader {
        sink(ConstantMapKind::Vertex);
    }
    value
}

/// 血しぶきシェーダの生成結果モデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BloodSplatterInit {
    /// パス識別子の初期値（0x17）。
    pub pass_id: u32,
    /// グローバル値 A へ書かれる 4 成分。
    pub value_a: [f32; 4],
}

/// 白色フラッシュテクスチャ取得要求の記録。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureRequest {
    /// 生成許可フラグ（常に true）。
    pub create_allowed: bool,
    /// 書き込み先が参照するテクスチャであること（常に true）。
    pub is_reference: bool,
    /// ミップマップ生成フラグ（常に false）。
    pub generate_mips: bool,
}

/// 血しぶきシェーダを生成する。
///
/// 既定値ペア (d1, d2) から value_a = (d1, d1, 0.0, d2) を組み立て、
/// パス識別子を 0x17 にし、白色フラッシュテクスチャの取得要求を返す。
pub fn new_blood_splatter(default_first: f32, default_second: f32) -> (BloodSplatterInit, TextureRequest) {
    let init = BloodSplatterInit {
        pass_id: 0x17,
        value_a: [default_first, default_first, 0.0, default_second],
    };
    let request = TextureRequest {
        create_allowed: true,
        is_reference: true,
        generate_mips: false,
    };
    (init, request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splatter_no_hit_writes_zero_result() {
        let mut g = SplatterGlobals {
            distance_factor: 9.0,
            result: [1.0; 4],
        };
        let cam = SplatterCamera {
            world_translate: Point3 { x: 0.0, y: 0.0, z: 0.0 },
            basis_direction: Point3 { x: 0.0, y: 0.0, z: 1.0 },
        };
        update_splatter_from_camera(&mut g, &cam, |_, _| None, |_| None);
        assert_eq!(g.distance_factor, 0.0);
        assert_eq!(g.result, [0.0, 0.0, 0.0, 0.1]);
    }

    #[test]
    fn splatter_hit_projects_and_clamps() {
        let mut g = SplatterGlobals::default();
        let cam = SplatterCamera {
            world_translate: Point3 { x: 0.0, y: 0.0, z: 0.0 },
            basis_direction: Point3 { x: 0.0, y: 0.0, z: 2.0 },
        };
        update_splatter_from_camera(
            &mut g,
            &cam,
            |_, _| Some(Point3 { x: 0.0, y: 0.0, z: 5.0 }),
            |_| Some((1.7, -0.25, 0.5)),
        );
        // 方向 (0,0,1) と差分 (0,0,1) の内積は 1。
        assert_eq!(g.distance_factor, 1.0);
        assert_eq!(g.result, [1.0, -1.0, 0.5, 0.1]);
    }

    #[test]
    fn pass_selection_swaps_indices() {
        assert_eq!(select_splatter_render_pass(0x2f0, [Some(10), Some(20)]), Some(20));
        assert_eq!(select_splatter_render_pass(0x2f1, [Some(10), Some(20)]), Some(10));
        assert_eq!(select_splatter_render_pass(0x100, [Some(10), Some(20)]), None);
    }

    #[test]
    fn blood_constant_scales_by_pass() {
        let input = BloodShaderInput {
            input_value: 2.0,
            input_scale: 3.0,
            scale_a: 0.5,
            scale_b: 0.25,
            current_pass_id: 0x2f0,
            distance_factor: 4.0,
            has_pixel_map: true,
            has_pixel_shader: false,
            has_vertex_map: true,
            has_vertex_shader: true,
        };
        let mut kinds = Vec::new();
        let v = apply_blood_shader(&input, &mut |k| kinds.push(k));
        // 2*3*0.5 = 3、パス 0x2f0 なので 4*0.25*3 = 3。
        assert_eq!(v, 3.0);
        assert_eq!(kinds, vec![ConstantMapKind::Vertex]);
    }

    #[test]
    fn splatter_init_values() {
        let (init, req) = new_blood_splatter(0.25, 0.75);
        assert_eq!(init.pass_id, 0x17);
        assert_eq!(init.value_a, [0.25, 0.25, 0.0, 0.75]);
        assert!(req.create_allowed && req.is_reference && !req.generate_mips);
    }
}
