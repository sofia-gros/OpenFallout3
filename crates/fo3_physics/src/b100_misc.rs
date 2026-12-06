//! B100: クローン・ダンプ・収集・初期化の雑多な行群。
//! 未モデル化 callee は名前つきシーム。下書きであり PASS は自己認証しない。

use crate::b100_refl::ReflObj;

/// Vec4 配列のスケール係数シーム定数（元はアドレス束縛の倍率）。
/// 呼び出し側が実値を渡す。

/// VA 0092be50 の力コントローラ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForceController {
    /// 力ベクトル。
    pub force: [f32; 4],
    /// 強さ。
    pub strength: f32,
}

impl ForceController {
    /// コンストラクタ要素: force は既定ベクトル（シーム定数）、strength は 0.0。
    pub fn new(default_force: [f32; 4]) -> Self {
        Self { force: default_force, strength: 0.0 }
    }

    /// VA 0092be50: 新規生成してから基底コピーシーム＋メンバーコピーを行う。
    pub fn clone_controller(
        &self,
        default_force: [f32; 4],
        copy_base: &mut dyn FnMut(&mut ForceController, &ForceController),
    ) -> ForceController {
        let mut clone = ForceController::new(default_force);
        copy_base(&mut clone, self);
        clone.force = self.force;
        clone.strength = self.strength;
        clone
    }
}

/// VA 00929ce0: 汎用クローン。生成＋コピーシームで表す。
pub fn clone_via_copy<T>(make: &dyn Fn() -> T, copy_members: &mut dyn FnMut(&mut T)) -> T {
    let mut clone = make();
    copy_members(&mut clone);
    clone
}

/// ダンプ出力先（名前つき要素の列）。
pub type DumpOut = Vec<(String, [f32; 4])>;

/// VA 009262f0: 基底ダンプシームの後、種別名要素を積み、
/// ローカル回転（四元数）とローカル位置（×倍率シーム）を積む。
pub fn dump_local_rot_pos(
    out: &mut DumpOut,
    base_dump: &mut dyn FnMut(&mut DumpOut),
    type_name: String,
    quat: [f32; 4],
    pos: [f32; 3],
    scale: f32,
) {
    base_dump(out);
    out.push((type_name, [0.0; 4]));
    out.push(("Local Rot".to_string(), quat));
    out.push((
        "Local Pos".to_string(),
        [pos[0] * scale, pos[1] * scale, pos[2] * scale, 0.0],
    ));
}

/// VA 00931450 のヒンジデータ。
pub struct HingeDumpData {
    /// ピボットA。
    pub pivot_a: [f32; 3],
    /// ピボットB。
    pub pivot_b: [f32; 3],
    /// 車軸B。
    pub axle_b: [f32; 3],
    /// 直交1。
    pub perp1: [f32; 3],
    /// 直交2。
    pub perp2: [f32; 3],
}

/// VA 00931450: 基底ダンプの後、データがあれば5要素を順に積む。
pub fn dump_hinge(
    out: &mut DumpOut,
    base_dump: &mut dyn FnMut(&mut DumpOut),
    data: Option<&HingeDumpData>,
) {
    base_dump(out);
    if let Some(d) = data {
        let push = |out: &mut DumpOut, name: &str, v: [f32; 3]| {
            out.push((name.to_string(), [v[0], v[1], v[2], 0.0]));
        };
        push(out, "PivotInA", d.pivot_a);
        push(out, "PivotInB", d.pivot_b);
        push(out, "AxleInB", d.axle_b);
        push(out, "Perp2AxleInA1", d.perp1);
        push(out, "Perp2AxleInA2", d.perp2);
    }
}

/// VA 0092ae90: 基底ダンプ＋種別名の後、位置（なければ既定ベクトル）を積み、
/// 速度はデータがある場合のみ差し替えてから積む。
pub fn dump_pos_vel(
    out: &mut DumpOut,
    base_dump: &mut dyn FnMut(&mut DumpOut),
    type_name: String,
    pos: Option<[f32; 3]>,
    vel: Option<[f32; 3]>,
    default_vec: [f32; 3],
    scale: f32,
) {
    base_dump(out);
    out.push((type_name, [0.0; 4]));
    let p = pos.unwrap_or(default_vec);
    let mut v = [p[0] * scale, p[1] * scale, p[2] * scale];
    out.push(("Pos".to_string(), [v[0], v[1], v[2], 0.0]));
    if let Some(vel) = vel {
        v = [vel[0] * scale, vel[1] * scale, vel[2] * scale];
    }
    out.push(("Vel".to_string(), [v[0], v[1], v[2], 0.0]));
}

/// VA 0092a6b0: 球リストのダンプ。各球について "Pos %d" と "Radius %d" を積む。
pub fn dump_spheres(
    out: &mut Vec<(String, [f32; 4])>,
    base_dump: &mut dyn FnMut(&mut Vec<(String, [f32; 4])>),
    type_name: String,
    entries: Option<&[[f32; 4]]>,
    scale: f64,
) {
    base_dump(out);
    out.push((type_name, [0.0; 4]));
    let count = entries.map(|e| e.len()).unwrap_or(0);
    out.push(("Num Spheres".to_string(), [count as f32, 0.0, 0.0, 0.0]));
    if let Some(entries) = entries {
        for (i, p) in entries.iter().enumerate() {
            let sc = scale;
            let v = [
                (p[0] as f64 * sc) as f32,
                (p[1] as f64 * sc) as f32,
                (p[2] as f64 * sc) as f32,
                0.0,
            ];
            out.push((format!("Pos {}", i), v));
            out.push((format!("Radius {}", i), [p[3], 0.0, 0.0, 0.0]));
        }
    }
}

/// VA 0092a0b0: スケール済み配列（シーム取得）があれば、scale≠1 のとき
/// 末尾から全要素へ scale を掛け、最後に末尾呼び出しシームを実行する。
pub fn scale_vec4_array(
    scaled: Option<&mut Vec<[f32; 4]>>,
    scale: f32,
    tail: &mut dyn FnMut(),
) {
    if let Some(arr) = scaled {
        if scale != 1.0 {
            let n = arr.len();
            let mut i = n;
            while i != 0 {
                i -= 1;
                let e = &mut arr[i];
                e[0] *= scale;
                e[1] *= scale;
                e[2] *= scale;
                e[3] *= scale;
            }
        }
    }
    tail();
}

/// VA 00925690 の結果レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScaledRecord {
    /// m30..m3c（スケール対象）。
    pub scaled: [f32; 4],
    /// m40..m4c（非対象）。
    pub plain: [f32; 4],
}

/// VA 00925690: 検索シームで得たレコードへ所有者の8値を書き、
/// scale≠1 のとき後半4値へ scale を掛け、最後に末尾呼び出しシームを実行する。
pub fn copy_owner_fields_scaled(
    found: Option<&mut ScaledRecord>,
    owner_fields: [f32; 8],
    scale: f32,
    tail: &mut dyn FnMut(),
) {
    if let Some(p) = found {
        p.plain = [owner_fields[0], owner_fields[1], owner_fields[2], owner_fields[3]];
        p.scaled = [owner_fields[4], owner_fields[5], owner_fields[6], owner_fields[7]];
        if scale != 1.0 {
            for v in p.scaled.iter_mut() {
                *v *= scale;
            }
        }
    }
    tail();
}

/// VA 00921920: 乱数シームを3回呼び、range=1-lo（lo はシーム定数）で
/// a,b,c を作り、初期化シームへ (a,b,c,1.0) を渡す。
pub fn random_triple_init(
    lo: f64,
    rand: &mut dyn FnMut() -> f64,
    init: &mut dyn FnMut(f32, f32, f32, f32),
) {
    let range = 1.0 - lo;
    let a = (rand() * range + lo) as f32;
    let b = (rand() * range + lo) as f32;
    let c = (rand() * range + lo) as f32;
    init(a, b, c, 1.0);
}

/// VA 0092c060 の出力レコード（unk10..unk34 の10要素）。
pub fn constraint_output_copy(
    base: &mut dyn FnMut(&mut [f32; 10]),
    source: Option<&[f32; 14]>,
    out: &mut [f32; 10],
) {
    base(out);
    let s = source.unwrap_or(&[0.0; 14]);
    // source の unk20..unk3C（要素2..9）と unk50/unk54（要素12,13）を写す
    out[0] = s[2];
    out[1] = s[3];
    out[2] = s[4];
    out[3] = s[5];
    out[4] = s[6];
    out[5] = s[7];
    out[6] = s[8];
    out[7] = s[9];
    out[8] = s[12];
    out[9] = s[13];
}

/// VA 0093cb40: 名前引きで有効な場合のみ、ポインタスロットを 0 にする。
/// 名前はアドレス束縛定数のためシーム引数で受ける。
pub fn zero_ptr_if_valid(object: &mut ReflObj, member_name: &str) {
    if object.valid(member_name) {
        object.set_ptr(member_name, 0);
    }
}

/// VA 009257b0: ボディがある場合、位置/回転を自身へ移し、ボディ側を
/// 既定位置（シーム）と単位四元数へ戻し、正規化シーム2件を呼ぶ。
/// 最後に末尾シームを常に呼ぶ。
pub fn swap_body_transform(
    self_pos: &mut [f32; 4],
    self_rot: &mut [f32; 4],
    body: Option<(&mut [f32; 4], &mut [f32; 4])>,
    default_pos: [f32; 4],
    normalize_pos: &mut dyn FnMut(&mut [f32; 4]),
    normalize_rot: &mut dyn FnMut(&mut [f32; 4]),
    tail: &mut dyn FnMut(Option<()>),
) {
    let had = body.is_some();
    if let Some((pos, rot)) = body {
        *self_pos = *pos;
        *self_rot = *rot;
        *pos = default_pos;
        rot[2] = 0.0;
        rot[1] = 0.0;
        rot[0] = 0.0;
        rot[3] = 1.0;
        normalize_pos(pos);
        normalize_rot(rot);
    }
    tail(if had { Some(()) } else { None });
}

/// VA 0092a1a0: 形状情報へ球リストを複写する（基底シーム→件数→クリア→複写）。
pub fn fill_sphere_info(
    info: &mut Vec<[f32; 4]>,
    base: &mut dyn FnMut(&mut Vec<[f32; 4]>),
    spheres: &[[f32; 4]],
) {
    base(info);
    let count = spheres.len();
    info.clear();
    info.resize(count, [0.0; 4]);
    for i in 0..count {
        info[i] = spheres[i];
    }
}

/// VA 009302a0 の生成物シーム記録。
pub struct ConstructedFromSrc {
    /// f1c。
    pub f1c: i32,
    /// f20。
    pub f20: i32,
    /// f14。
    pub f14: i32,
    /// f18。
    pub f18: i32,
}

/// VA 009302a0: src が無ければ即時復帰。4値を写し、生成シーム→登録→参照解放→
/// 検証シーム→使用シームの順に呼ぶ。
pub fn construct_from_src(
    src: Option<(i32, i32, i32, i32, i64)>,
    hooks: &mut ConstructHooks,
) -> Option<ConstructedFromSrc> {
    let (f8, fc, f10, f14, shape) = src?;
    let out = ConstructedFromSrc { f1c: f8, f20: fc, f14: f10, f18: f14 };
    let obj = (hooks.make)(shape);
    (hooks.add)(obj);
    (hooks.remove_ref)(obj);
    if let Some(p18) = (hooks.lookup_p18)(shape) {
        (hooks.fixup)(p18);
    }
    (hooks.use_src)(shape);
    Some(out)
}

/// VA 009302a0 のシーム束。
pub struct ConstructHooks {
    /// 新規生成（shape, 0）。
    pub make: Box<dyn FnMut(i64) -> i64>,
    /// 登録。
    pub add: Box<dyn FnMut(i64)>,
    /// 参照解放。
    pub remove_ref: Box<dyn FnMut(i64)>,
    /// shape から p18 を引く（無ければ None）。
    pub lookup_p18: Box<dyn FnMut(i64) -> Option<i64>>,
    /// p18 の修正。
    pub fixup: Box<dyn FnMut(i64)>,
    /// src の使用開始。
    pub use_src: Box<dyn FnMut(i64)>,
}

/// VA 009303a0: ストリーム登録。容量不足なら拡張シームを呼び、値シームを登録し、
/// データレコード（関数ポインタ4件はシーム定数）を構築して基底シームへ渡す。
pub fn stream_register(
    index: u32,
    count: u32,
    unk0e: u16,
    value_of: &dyn Fn() -> i32,
    grow: &mut dyn FnMut(u32),
    register: &mut dyn FnMut(u32, i32),
    base: &mut dyn FnMut([i64; 6]),
    fn_ptrs: [i64; 4],
) {
    let value = value_of();
    if index >= count {
        grow(unk0e as u32 + index);
    }
    register(index, value);
    base([0, 0, fn_ptrs[0], fn_ptrs[1], fn_ptrs[2], fn_ptrs[3]]);
}

/// VA 0092ecb0: クリーンアップ手順。ready でなければ 0 を返す。
/// 各段階はシームで、順序はトレース通り。query の結果が戻り値になる。
pub fn cleanup_sequence(
    ready: bool,
    hooks: &mut CleanupHooks,
) -> i32 {
    let mut result = 0;
    if ready {
        (hooks.step1)();
        if hooks.flag_a && hooks.callback.is_some() {
            let mut cb = hooks.callback.take().unwrap();
            cb();
            hooks.flag_a = false;
        }
        (hooks.unregister)();
        (hooks.step2)();
        if hooks.interface_active {
            let count = (hooks.query)();
            result = if count > 0 { 1 } else { 0 };
            (hooks.array_dtor)();
        }
        (hooks.step3)();
        hooks.ready_flag = false;
    }
    result
}

/// VA 0092ecb0 のシーム束。
pub struct CleanupHooks {
    /// 最初の後片付け。
    pub step1: Box<dyn FnMut()>,
    /// 条件付きコールバックの有無フラグ。
    pub flag_a: bool,
    /// 条件付きコールバック。
    pub callback: Option<Box<dyn FnMut()>>,
    /// 登録解除シーム（2件分を1つに集約）。
    pub unregister: Box<dyn FnMut()>,
    /// 第2段階。
    pub step2: Box<dyn FnMut()>,
    /// インターフェースがアクティブか。
    pub interface_active: bool,
    /// query（件数を返す）。
    pub query: Box<dyn FnMut() -> i32>,
    /// 一時配列の破棄。
    pub array_dtor: Box<dyn FnMut()>,
    /// 最終段階。
    pub step3: Box<dyn FnMut()>,
    /// ready フラグの書き戻し先。
    pub ready_flag: bool,
}

/// VA 00925740: ハンドル取得シームで出力が得られた場合のみ、
/// (first, second) を入れ替えてコピーシームを2回呼び、最後に値処理と解放を行う。
pub fn copy_swapped_handle(
    get: &mut dyn FnMut() -> Option<(i64, i64)>,
    copy: &mut dyn FnMut(i64, i64),
    process_value: &mut dyn FnMut(),
    release: &mut dyn FnMut(),
) {
    let handle = get();
    if let Some((first, second)) = handle {
        copy(first, second);
        copy(second, first);
    }
    process_value();
    release();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn force_controller_clone() {
        let src = ForceController { force: [1.0, 2.0, 3.0, 4.0], strength: 9.0 };
        let mut base_calls = 0;
        let clone = src.clone_controller([7.0; 4], &mut |d, _s| {
            base_calls += 1;
            d.strength = -1.0; // 基底コピーが書いた値は後段のメンバーコピーで上書きされる
        });
        assert_eq!(base_calls, 1);
        assert_eq!(clone.force, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(clone.strength, 9.0);
    }

    #[test]
    fn scale_array_reverse_walk() {
        let mut arr = vec![[1.0f32; 4], [2.0f32; 4]];
        let mut tail = 0;
        scale_vec4_array(Some(&mut arr), 3.0, &mut || tail += 1);
        assert_eq!(arr, vec![[3.0; 4], [6.0; 4]]);
        assert_eq!(tail, 1);
        scale_vec4_array(None, 3.0, &mut || tail += 1);
        assert_eq!(tail, 2);
    }

    #[test]
    fn random_triple() {
        let mut vals = vec![0.0f64, 0.5, 1.0].into_iter();
        let mut got = Vec::new();
        random_triple_init(0.25, &mut || vals.next().unwrap(), &mut |a, b, c, d| {
            got = vec![a, b, c, d]
        });
        assert_eq!(got, vec![0.25, 0.625, 1.0, 1.0]);
    }

    #[test]
    fn dump_spheres_names() {
        let mut out = Vec::new();
        let entries = [[1.0, 2.0, 3.0, 4.0]];
        dump_spheres(&mut out, &mut |_| {}, "T".into(), Some(&entries), 2.0);
        assert_eq!(out[1].0, "Num Spheres");
        assert_eq!(out[2].0, "Pos 0");
        assert_eq!(out[2].1, [2.0, 4.0, 6.0, 0.0]);
        assert_eq!(out[3].0, "Radius 0");
        assert_eq!(out[3].1[0], 4.0);
    }

    #[test]
    fn constraint_output_offsets() {
        let src: [f32; 14] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0];
        let mut out = [0.0f32; 10];
        constraint_output_copy(&mut |_| {}, Some(&src), &mut out);
        assert_eq!(out, [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 12.0, 13.0]);
    }
}
