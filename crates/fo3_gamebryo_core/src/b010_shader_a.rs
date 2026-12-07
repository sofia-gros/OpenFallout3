//! B010 ドラフト: シェーダ関連の行群。
//!
//! 描画そのものは現代化層だが、ここで扱うのはゲーム側から見える
//! 計算 (合致判定・パス選択・照明パラメータ・粒子コピー) であり、
//! 原典トレースの順序と定数をそのまま再現する。外部呼び出しは
//! イベントまたはシームとして表す。

/// 型コードを保持する結果オブジェクトの要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypedResult {
    /// 種別コード (対象は 0xe)。
    pub kind: u32,
}

/// 所有者側の要素。種別 3 で結果を引く操作をシームとして受ける。
pub struct BoltOwner<'a> {
    /// 要素列 (不在の要素は None)。
    pub items: Vec<Option<&'a dyn Fn(u32) -> Option<TypedResult>>>,
    /// 参照カウント対象のカウンタ (呼び出しごとに減算される共有値)。
    pub shared_counter: &'a mut i32,
    /// 共有参照が残っているかどうか。
    pub shared_ref_present: bool,
}

/// 稲妻形状の所有者に対する走査。要素を順に引き、種別 3 の結果のうち
/// 種別コード 0xe のものが探し対象と一致したら、その添字でスロット
/// 処理を呼ぶ。走査後、共有カウンタを 1 減らし、正でなければ共有参照を
/// 解放してカウンタを 0 に戻す。所有者か対象が無ければ即座に戻る。
pub fn scan_bolt_owner(
    owner: Option<&mut BoltOwner>,
    wanted: Option<&TypedResult>,
    slot_action: &mut dyn FnMut(usize),
    release_shared: &mut dyn FnMut(),
) {
    let (owner, wanted) = match (owner, wanted) {
        (Some(o), Some(w)) => (o, w),
        _ => return,
    };
    let count = owner.items.len();
    let mut i = 0_usize;
    if count > 0 {
        loop {
            let result = match owner.items.get(i) {
                Some(Some(getter)) => getter(3),
                _ => None,
            };
            let matched = match result {
                None => None,
                Some(r) => {
                    if r.kind == 0xe {
                        Some(r)
                    } else {
                        None
                    }
                }
            };
            if let Some(v) = matched {
                if std::ptr::eq(&v, wanted) || v == *wanted {
                    slot_action(i);
                }
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    *owner.shared_counter -= 1;
    if *owner.shared_counter > 0 {
        return;
    }
    if owner.shared_ref_present {
        release_shared();
        owner.shared_ref_present = false;
    }
    *owner.shared_counter = 0;
}

/// 稲妻プロパティの取り付け結果イベント。
#[derive(Clone, Debug, PartialEq)]
pub enum BoltAttachEvent {
    /// 子として取り付けた (新規作成した形状の複製)。
    AttachChild,
    /// 取り付けた子へ初期化呼び出し (0, 0)。
    InitChild(i32, i32),
    /// 共有カウンタの増加。
    IncrementShared,
    /// プロパティへ対象を登録した。
    RegisterTarget,
}

/// ノードへ稲妻プロパティを取り付ける。ノードが無ければ 0 を返す。
/// 形状を複製して子に付け、初期化し、種別 3 のプロパティを引き、
/// その種別コードが 0xe なら共有カウンタを増やして登録し、
/// プロパティを返す。該当が無ければ 0 を返す。
pub fn attach_bolt_property(
    has_node: bool,
    property_kind: Option<u32>,
    events: &mut Vec<BoltAttachEvent>,
) -> bool {
    if !has_node {
        return false;
    }
    events.push(BoltAttachEvent::AttachChild);
    events.push(BoltAttachEvent::InitChild(0, 0));
    let is_shader = property_kind.map(|k| k == 0xe).unwrap_or(false);
    if property_kind.is_some() && is_shader {
        events.push(BoltAttachEvent::IncrementShared);
        events.push(BoltAttachEvent::RegisterTarget);
        return true;
    }
    false
}

/// 遠景樹シェーダのプログラム選択。引数 0x236 では第 1 スロット、
/// 0x237 では第 2 スロットを現在値として記録する。どちらの場合も
/// バインド済みプログラムスロットは保持プログラムで差し替えられ、
/// その差し替え結果 (保持プログラムそのもの) が返る。
/// それ以外では何もしない (原典の既定分岐は戻り値未定義のため対象外)。
pub fn distant_tree_select_program(
    code: u32,
    slot_a: i32,
    slot_b: i32,
    program: i32,
    bound_program: &mut i32,
    current: &mut i32,
) -> Option<i32> {
    match code {
        0x236 => {
            *current = slot_a;
            *bound_program = program;
            Some(program)
        }
        0x237 => {
            *current = slot_b;
            *bound_program = program;
            Some(program)
        }
        _ => None,
    }
}

/// 霧と照明から遠景樹シェーダの定数を決める計算。
/// 霧があれば開始・終了・色・指数を取り、両端が 0 なら
/// (500000, 0, 指数, 0) と既定色、そうでなければ
/// (終了, 終了-開始, 指数, 0) と (色, 1) を使う。
/// モード 15 の場合は環境色だけを既定色で埋めて終わる。
/// それ以外は光源の環境色 2 件と、光源方向の反転を方向色に使う。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightingConstants {
    /// 霧パラメータ組。
    pub fog_params: [f32; 4],
    /// 霧色組。
    pub fog_color: [f32; 4],
    /// 環境色 1。
    pub ambient_a: [f32; 4],
    /// 環境色 2。
    pub ambient_b: [f32; 4],
    /// 方向色 (光源方向の反転)。
    pub direction_color: [f32; 4],
}

/// 霧の入力要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogInput {
    /// 開始距離。
    pub start: f32,
    /// 終了距離。
    pub end: f32,
    /// 色 (rgb)。
    pub color: [f32; 3],
    /// 指数。
    pub power: f32,
}

/// 光源の入力要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightInput {
    /// 方向 (正規化前)。
    pub direction: [f32; 3],
    /// 環境色 1 (rgb)。
    pub ambient_a: [f32; 3],
    /// 環境色 2 (rgb)。
    pub ambient_b: [f32; 3],
}

/// 遠景樹の照明で使う既定色 (原典バイナリで実測した 4 成分値)。
/// 霧の零分岐の霧色と、モード 15 の環境色 2・方向色に複写される。
pub const DISTANT_TREE_DEFAULT_COLOR: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// 光源方向の正規化で使う長さの閾値 (原典バイナリで実測した
/// 単精度値。ビット列で指定し、10 進リテラルの丸めを避ける)。
pub const DISTANT_TREE_NORMALISE_THRESHOLD: f32 = f32::from_bits(0x358637BD);

/// 遠景樹の照明定数を、既存の状態へ書き込む形で計算する。
/// 霧が無ければ霧パラメータと霧色には触れず、光源が無ければ
/// 環境色と方向色には触れない (原典は不在時に既定値で埋めない)。
/// 光源方向の正規化は原典の形: 長さが閾値を超えれば逆数を掛け、
/// そうでなければ零ベクトルになる。長さと閾値の比較は単精度で行う。
pub fn distant_tree_lighting(
    out: &mut LightingConstants,
    fog: Option<FogInput>,
    mode_is_15: bool,
    mode15_ambient: [f32; 4],
    light: Option<LightInput>,
) {
    if let Some(fog) = fog {
        if fog.end == 0.0 && fog.start == 0.0 {
            out.fog_params = [500000.0, 0.0, fog.power, 0.0];
            out.fog_color = DISTANT_TREE_DEFAULT_COLOR;
        } else {
            out.fog_params = [fog.end, fog.end - fog.start, fog.power, 0.0];
            out.fog_color = [fog.color[0], fog.color[1], fog.color[2], 1.0];
        }
    }
    if mode_is_15 {
        out.ambient_a = mode15_ambient;
        out.ambient_b = DISTANT_TREE_DEFAULT_COLOR;
        out.direction_color = DISTANT_TREE_DEFAULT_COLOR;
        return;
    }
    if let Some(light) = light {
        let len = (light.direction[0] * light.direction[0]
            + light.direction[1] * light.direction[1]
            + light.direction[2] * light.direction[2])
            .sqrt();
        let dir = if len > DISTANT_TREE_NORMALISE_THRESHOLD {
            let inv = 1.0 / len;
            [
                light.direction[0] * inv,
                light.direction[1] * inv,
                light.direction[2] * inv,
            ]
        } else {
            [0.0; 3]
        };
        out.ambient_a = [light.ambient_a[0], light.ambient_a[1], light.ambient_a[2], 1.0];
        out.ambient_b = [light.ambient_b[0], light.ambient_b[1], light.ambient_b[2], 1.0];
        out.direction_color = [-dir[0], -dir[1], -dir[2], 1.0];
    }
}

/// 粒子 1 件の記録 (32 バイト)。浮動小数 4 成分 (y, x, 濃度, z の
/// 順に格納) の後に整数フィールド 4 件が続く。原典の複製は記録全体を
/// そのまま移すため、整数フィールドも含めて保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleRecord {
    /// 第 1 成分 (y)。
    pub y: f32,
    /// 第 2 成分 (x)。
    pub x: f32,
    /// 第 3 成分 (濃度)。
    pub scalar: f32,
    /// 第 4 成分 (z)。
    pub z: f32,
    /// 残りの整数フィールド 4 件。
    pub extra: [i32; 4],
}

/// 粒子データの複製。元の有効数だけ記録全体をコピーし、残りの枠は
/// 浮動小数成分だけを (0, 0, -100000, 0) で埋める (y, x, 濃度, z の
/// 順に代入される原典の順序を再現。整数フィールドには触れない)。
/// 最大数は共有キャッシュで決まる: キャッシュが 0 のときだけ
/// 描画レベルから決め直し (2 以上なら 114、そうでなければ 40)、
/// 最初の呼び出しの値が以後も使われる。
pub fn copy_particles_from_source(
    dest: &mut [ParticleRecord],
    source: &[ParticleRecord],
    renderer_level: u32,
    max_particles_cache: &mut u32,
) {
    let active = source.len().min(dest.len());
    dest[..active].copy_from_slice(&source[..active]);
    if *max_particles_cache == 0 {
        *max_particles_cache = if renderer_level >= 2 { 114 } else { 40 };
    }
    let max = *max_particles_cache as usize;
    let mut i = active;
    while i < max && i < dest.len() {
        dest[i].y = 0.0;
        dest[i].x = 0.0;
        dest[i].scalar = -100000.0;
        dest[i].z = 0.0;
        i += 1;
    }
}

