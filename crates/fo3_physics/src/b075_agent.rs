//! B075 下書き: 接触エージェント処理・掃引クエリフレーム組み立て・
//! リソース内容解決・タスク設定構造体の初期化。
//!
//! 骨格となる分岐と順序は計算トレースどおりに着地させ、
//! 他行担当の本体 (GSK 判定、接点生成、変換合成など) は名前つき
//! シームとして明示する。検証は後段フェーズで行う。

use crate::b075_gsk::{Transform, Vec4};

/// 接触処理の入力 (2 剛体と衝突情報の要約)。
#[derive(Clone, Copy, Debug, Default)]
pub struct AgentInput {
    /// A 側形状の種別。
    pub shape_type_a: i32,
    /// A 側形状の溶接種別。
    pub welding_type_a: i32,
    /// B 側形状の種別。
    pub shape_type_b: i32,
    /// 衝突許容距離。
    pub tolerance: f32,
    /// 接触生成の距離上限 (通常)。
    pub create_contact: f32,
    /// 接触生成の距離上限 (4 次元)。
    pub create_4d_contact: f32,
    /// 接触ハンドリングが有効か。
    pub contact_handling: bool,
}

/// 接触多様体の要約。
#[derive(Clone, Debug, Default)]
pub struct Manifold {
    /// 接点数 (バイト値として保持される原典の数え方を i32 で表す)。
    pub count: i32,
    /// 先頭フィーチャの識別子。
    pub first_feature_id: u16,
}

/// エージェントの永続データ。
#[derive(Clone, Copy, Debug, Default)]
pub struct AgentData {
    /// フラグ群 (0x10 が溶接済み印)。
    pub flags: u32,
}

/// 接触出力の受け皿。
#[derive(Clone, Debug, Default)]
pub struct AgentOutput {
    /// 接点バッファ (位置・法線・識別子)。
    pub points: Vec<(Vec4, Vec4, u16)>,
    /// 次の書き込み位置。
    pub next: usize,
    /// 潜在接点リストがあるか。
    pub has_potential: bool,
    /// 潜在接点として登録された接点の位置。
    pub potential_entries: Vec<usize>,
    /// 代表として登録された接点の位置。
    pub representatives: Vec<usize>,
}

/// 接触エージェントの外部処理シーム群。
pub trait AgentSeams {
    /// GSK 判定を行い、分離法線と B 上の点を返す (成功で true)。
    fn gsk_process(&mut self, input: &AgentInput, normal: &mut Vec4, point_on_b: &mut Vec4) -> bool;
    /// 多様体を出力先へ流す (既存接点の代表化)。
    fn flush_manifold(&mut self, manifold: &Manifold, output: &mut AgentOutput);
    /// 形状の溶接接点計算。戻り値 0 = 失敗、1 = 溶接成立、その他 = 継続。
    fn weld_contact_point(&mut self, is_b: bool, point_on_b: &Vec4, normal: &Vec4) -> i32;
    /// キャッシュから最近接インデックスを得る。
    fn closest_index(&mut self, manifold: &Manifold) -> i32;
    /// 残り接点の生成 (count が closest を超えるとき)。
    fn generate_remaining(&mut self, manifold: &Manifold, closest: i32, output: &mut AgentOutput);
    /// 接点の追加判定 (接点を直接書き換える)。戻り値 4/5/6 が特殊経路、
    /// それ以外は前進量。
    fn add_point(&mut self, manifold: &mut Manifold, point: &mut (Vec4, Vec4, u16)) -> i32;
    /// 管理者への接点登録 (失敗時は 0xFFFF)。
    fn manager_add_contact(&mut self, output: &AgentOutput) -> u16;
    /// 管理者の枠予約。
    fn manager_reserve(&mut self, n: i32) -> bool;
    /// 多様体の先頭要素を取り除く。
    fn remove_first(&mut self, manifold: &mut Manifold);
}

/// 接触エージェント処理。
/// 判定成功で既存多様体を流して終わり、失敗時は溶接を試し、
/// 最近接の代表点を書き、距離上限内なら接点追加の手続きへ進み、
/// 最後に潜在リストがあれば代表登録を行う。
#[allow(clippy::too_many_arguments)]
pub fn process_agent<S: AgentSeams>(
    seams: &mut S,
    input: &AgentInput,
    entry_present: bool,
    agent_data: &mut AgentData,
    manifold: &mut Manifold,
    separating_normal: &mut Vec4,
    output: &mut AgentOutput,
    dim_a: i32,
    dim_b: i32,
) {
    agent_data.flags &= !0x10;
    let mut point_on_b = Vec4::default();
    if seams.gsk_process(input, separating_normal, &mut point_on_b) {
        if manifold.count != 0 {
            seams.flush_manifold(manifold, output);
        }
        return;
    }
    let mut welded_normal = *separating_normal;
    let mut weld: Option<i32> = None;
    if input.shape_type_b == 4 {
        weld = Some(seams.weld_contact_point(true, &point_on_b, &welded_normal));
    } else if input.shape_type_a == 4 && input.welding_type_a != 6 {
        welded_normal = welded_normal.neg3();
        let w = seams.weld_contact_point(false, &point_on_b, &welded_normal);
        welded_normal = welded_normal.neg3();
        weld = Some(w);
    }
    if let Some(w) = weld {
        if w == 0 {
            seams.flush_manifold(manifold, output);
            return;
        }
        if w == 1 {
            agent_data.flags |= 0x10;
        }
    }
    let closest = seams.closest_index(manifold);
    let result_points = output.next;
    if manifold.count > closest {
        seams.generate_remaining(manifold, closest, output);
    }
    let mut point_index = output.next;
    if output.points.len() <= point_index {
        output.points.resize(point_index + 1, (Vec4::default(), Vec4::default(), 0));
    }
    output.points[point_index].0 = point_on_b;
    output.points[point_index].1 = welded_normal;
    'representative: {
        if closest != 0 {
            output.points[point_index].2 = manifold.first_feature_id;
            output.next += 1;
            break 'representative;
        }
        let dimensions = dim_b + dim_a;
        let limit = if dimensions == 4 {
            input.create_4d_contact
        } else {
            input.create_contact
        };
        if !(separating_normal.w < limit) {
            break 'representative;
        }
        let result = {
            let mut point = output.points[point_index];
            let r = seams.add_point(manifold, &mut point);
            output.points[point_index] = point;
            r
        };
        match result {
            4 => {
                if output.points[point_index].2 != 0xFFFF {
                    output.next += 1;
                    break 'representative;
                }
                if output.has_potential && entry_present {
                    if seams.manager_reserve(1) {
                        seams.remove_first(manifold);
                        point_index = result_points;
                        break 'representative;
                    }
                    output.potential_entries.push(point_index);
                } else {
                    let id = seams.manager_add_contact(output);
                    output.points[point_index].2 = id;
                    if id == 0xFFFF {
                        seams.remove_first(manifold);
                        point_index = result_points;
                        break 'representative;
                    }
                    manifold.first_feature_id = id;
                }
                output.next += 1;
            }
            5 => {
                point_index = result_points;
            }
            6 => {
                output.next -= 1;
                point_index = result_points;
            }
            r => {
                point_index = (result_points as i32 + r) as usize;
            }
        }
    }
    if output.has_potential && point_index < output.next {
        output.representatives.push(point_index);
    }
}

/// 掃引クエリの入力 (2 剛体とステップ時刻情報、補助ベクトル群)。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryInput {
    /// 第 1 剛体 (掃引変換はこの後の領域、ベクトルは末尾領域に持つ)。
    pub body_a: Transform,
    /// 第 2 剛体。
    pub body_b: Transform,
    /// ステップの時刻。
    pub step_time: f32,
    /// ステップの係数 (f との積が補間量になる)。
    pub step_scale: f32,
    /// 符号反転して第 1 合成ベクトルの w へ入るスカラ。
    pub scalar: f32,
    /// 相対変換で写すベクトル 1。
    pub vec20: Vec4,
    /// 相対変換で写すベクトル 2。
    pub vec30: Vec4,
    /// 第 1 フレームで写すベクトル。
    pub vec50: Vec4,
    /// 第 1 剛体の末尾ベクトル (そのままコピーされる)。
    pub vec_a80: Vec4,
    /// 第 2 剛体の末尾ベクトル (相対変換で写す)。
    pub vec_b80: Vec4,
    /// 逆回転対象の点列 2 点。
    pub points: [Vec4; 2],
}

/// 掃引クエリフレームの組み立てシーム群。
pub trait QueryFrameSeams {
    /// 掃引補間した変換を作る (剛体・ステップ時刻・補間量)。
    fn swept_lerp(&mut self, body: &Transform, step_time: f32, t: f32) -> Transform;
    /// 相対変換を作る。
    fn relative(&mut self, a: &Transform, b: &Transform) -> Transform;
    /// 変換でベクトルを写す (第 1 の写し方)。
    fn transform_a(&mut self, rel: &Transform, v: &Vec4) -> Vec4;
    /// 変換でベクトルを写す (第 2 の写し方)。
    fn transform_b(&mut self, rel: &Transform, v: &Vec4) -> Vec4;
    /// 変換でベクトルを写す (第 3 の写し方)。
    fn transform_e(&mut self, frame: &Transform, v: &Vec4) -> Vec4;
    /// 逆回転で点列を写す。
    fn rotate_inverse_points(&mut self, rotation: &Transform, points: &[Vec4; 2]) -> [Vec4; 2];
}

/// 掃引クエリフレームの組み立て結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryFrames {
    /// 第 1 フレーム。
    pub first: Transform,
    /// 第 2 フレーム。
    pub second: Transform,
    /// 相対変換。
    pub relative: Transform,
    /// 合成ベクトル 1 (w に -scalar が入る)。
    pub composed_a: Vec4,
    /// 合成ベクトル 2。
    pub composed_b: Vec4,
    /// 末尾合成ベクトル。
    pub composed_e: Vec4,
    /// 逆回転された点列。
    pub rotated_points: [Vec4; 2],
    /// コピーされたベクトル。
    pub copied: Vec4,
    /// 第 2 剛体の末尾ベクトルを相対変換で写したもの。
    pub composed_b80: Vec4,
}

/// 掃引クエリフレームの組み立て: t = step_scale * f を両剛体へ適用し、
/// 相対変換を作って補助ベクトルを順に写す (写し本体はシーム)。
pub fn build_query_frames<S: QueryFrameSeams>(
    seams: &mut S,
    input: &QueryInput,
    f: f32,
) -> QueryFrames {
    let t = input.step_scale * f;
    let first = seams.swept_lerp(&input.body_a, input.step_time, t);
    let second = seams.swept_lerp(&input.body_b, input.step_time, t);
    let relative = seams.relative(&first, &second);
    let mut composed_a = seams.transform_a(&relative, &input.vec20);
    let composed_b = seams.transform_b(&relative, &input.vec30);
    composed_a.w = -input.scalar;
    let copied = input.vec_a80;
    let rotated_points = seams.rotate_inverse_points(&first, &input.points);
    let composed_b80 = seams.transform_b(&relative, &input.vec_b80);
    let composed_e = seams.transform_e(&first, &input.vec50);
    QueryFrames {
        first,
        second,
        relative,
        composed_a,
        composed_b,
        composed_e,
        rotated_points,
        copied,
        composed_b80,
    }
}

/// リソース内容の解決結果シーム (実データの所有権まわりは別系統の担当)。
pub trait ResourceSeams {
    /// 無条件の前処理。
    fn prepare(&mut self);
    /// 入力があるときだけ行う前処理。
    fn prepare_input(&mut self);
    /// 既存データの最上位オブジェクト。
    fn top_level(&mut self) -> Option<u64>;
    /// 既存データの型名。
    fn finish_type(&mut self) -> Option<String>;
    /// 名前がレジストリ既知かどうか。
    fn name_known(&mut self, name: &str) -> bool;
    /// 型管理者の検索。
    fn lookup_manager(&mut self, name: &str) -> bool;
    /// 登録項目の適用 (見つかった項目だけに適用し解放する)。
    fn apply_entries(&mut self);
    /// データの破棄。
    fn destroy_data(&mut self);
    /// 既定内容の構築 (2 段: 本体と型名)。
    fn build_default(&mut self) -> (u64, String);
    /// 文字列の一致比較。
    fn strings_equal(&mut self, a: &str, b: &str) -> bool;
}

/// リソースハンドルの内容解決の下書き。
/// データがあればそれを使い、無ければ名前の既知判定→管理者適用→
/// 既定構築の順に進み、最後に期待型名と一致すれば 0 を返す。
pub fn resolve_contents<S: ResourceSeams>(
    seams: &mut S,
    expected: Option<&str>,
    input_present: bool,
    has_data: bool,
    name: &str,
) -> u64 {
    seams.prepare();
    if input_present {
        seams.prepare_input();
    }
    let mut contents_ptr;
    let contents_type: Option<String>;
    if has_data {
        contents_ptr = seams.top_level().unwrap_or(0);
        contents_type = seams.finish_type();
    } else if !seams.name_known(name) && seams.lookup_manager(name) {
        seams.apply_entries();
        contents_ptr = seams.top_level().unwrap_or(0);
        contents_type = seams.finish_type();
        seams.destroy_data();
    } else {
        let (p, t) = seams.build_default();
        contents_ptr = p;
        contents_type = Some(t);
    }
    if let (Some(exp), Some(ct)) = (expected, &contents_type) {
        if seams.strings_equal(exp, ct) {
            contents_ptr = 0;
        }
    }
    contents_ptr
}

/// タスク設定構造体の初期値 (コンストラクタの初期化リストそのまま)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskOptions {
    /// 汎用整数 08。
    pub value08: i32,
    /// 汎用整数 0C。
    pub value0c: i32,
    /// センチネル -1 の項目 10。
    pub value10: i32,
    /// センチネル -1 の項目 14。
    pub value14: i32,
    /// 真偽項目 18。
    pub flag18: bool,
    /// 汎用整数 34。
    pub value34: i32,
    /// 汎用整数 38。
    pub value38: i32,
    /// 汎用整数 3C。
    pub value3c: i32,
    /// 汎用整数 40。
    pub value40: i32,
    /// 汎用整数 44。
    pub value44: i32,
    /// 汎用整数 48。
    pub value48: i32,
    /// 汎用整数 4C。
    pub value4c: i32,
    /// フラグワード 0x103 の項目。
    pub flags_word: i32,
    /// 1 で初期化される項目。
    pub value130: i32,
}

impl Default for TaskOptions {
    /// 原典コンストラクタの初期化リスト: 大半は 0、2 項目が -1、
    /// フラグワードが 0x103、末尾項目が 1。
    fn default() -> Self {
        Self {
            value08: 0,
            value0c: 0,
            value10: -1,
            value14: -1,
            flag18: false,
            value34: 0,
            value38: 0,
            value3c: 0,
            value40: 0,
            value44: 0,
            value48: 0,
            value4c: 0,
            flags_word: 0x103,
            value130: 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// コンストラクタ初期値: センチネルとフラグワードを確認する。
    #[test]
    fn task_options_defaults() {
        let o = TaskOptions::default();
        assert_eq!(o.value10, -1);
        assert_eq!(o.value14, -1);
        assert_eq!(o.flags_word, 0x103);
        assert_eq!(o.value130, 1);
        assert!(!o.flag18);
        assert_eq!(o.value08, 0);
    }
}
