//! B130 下書き: 戦闘目標・行動コンストラクタ群。
//! 各コンストラクタは基底初期化の後に、名前付きリストへ (id, value) を
//! トレース順に登録する呼び出し列だけを行う。登録先リストの実体は
//! シームであり、ここでは呼び出し列そのものを記録して返す。

/// リスト登録呼び出し1件: (リスト番号, id, value)。リスト番号は
/// トレース上の出現順に 0,1,2,... と割り当てる。
pub type RegCall = (u8, i32, i32);

fn build(calls: &[RegCall], kind: Option<i32>, extra: Option<i32>) -> GoalDraft {
    GoalDraft { calls: calls.to_vec(), kind, extra }
}

/// コンストラクタの下書き結果。
#[derive(Clone, Debug, PartialEq)]
pub struct GoalDraft {
    pub calls: Vec<RegCall>,
    /// トレースが kind へ代入する場合のみ Some。
    pub kind: Option<i32>,
    /// トレースが追加フィールドへ 1 を代入する場合のみ Some。
    pub extra: Option<i32>,
}

/// 0079d7e0: リストa(2,8), リストb(1,8)
pub fn goal_79d7e0() -> GoalDraft { build(&[(0, 2, 8), (1, 1, 8)], None, None) }
/// 0079d860: 前提(2,9), 効果(1,9)
pub fn goal_79d860() -> GoalDraft { build(&[(0, 2, 9), (1, 1, 9)], None, None) }
/// 0079d210: 前提(3,0), 効果(0,1)
pub fn goal_79d210() -> GoalDraft { build(&[(0, 3, 0), (1, 0, 1)], None, None) }
/// 0079d660: 前提(19,3), 効果(17,15), kind=3
pub fn goal_79d660() -> GoalDraft { build(&[(0, 19, 3), (1, 17, 15)], Some(3), None) }
/// 0079d760: 前提(19,4), 効果(1,6), kind=4
pub fn goal_79d760() -> GoalDraft { build(&[(0, 19, 4), (1, 1, 6)], Some(4), None) }
/// 0079d8e0: 前提(3,0), 効果(17,60)
pub fn goal_79d8e0() -> GoalDraft { build(&[(0, 3, 0), (1, 17, 60)], None, None) }
/// 0079d5e0: 前提(19,2), 効果(1,5), kind=2
pub fn goal_79d5e0() -> GoalDraft { build(&[(0, 19, 2), (1, 1, 5)], Some(2), None) }
/// 0079d9f0: 前提(2,16), 効果(1,16)
pub fn goal_79d9f0() -> GoalDraft { build(&[(0, 2, 16), (1, 1, 16)], None, None) }
/// 0079d320: リストA(14,1), リストA(15,0), リストB(14,0)
pub fn goal_79d320() -> GoalDraft { build(&[(0, 14, 1), (0, 15, 0), (1, 14, 0)], None, None) }
/// 0079d290: 前提(18,16), 前提(3,1), 効果(3,0)
pub fn goal_79d290() -> GoalDraft { build(&[(0, 18, 16), (0, 3, 1), (1, 3, 0)], None, None) }
/// 0079d960: 前提(3,0), 前提(9,0), 効果(9,1)
pub fn goal_79d960() -> GoalDraft { build(&[(0, 3, 0), (0, 9, 0), (1, 9, 1)], None, None) }
/// 0079d3b0: 前提(15,1), 前提(1,8), 前提(1,7), 効果(15,0)
pub fn goal_79d3b0() -> GoalDraft { build(&[(0, 15, 1), (0, 1, 8), (0, 1, 7), (1, 15, 0)], None, None) }
/// 0079d450: 第1(0x16,0xffff0016), 第1(0xf,0), 第2(0xd,0xffff0016)
pub fn goal_79d450() -> GoalDraft { build(&[(0, 0x16, 0xffff0016u32 as i32), (0, 0xf, 0), (1, 0xd, 0xffff0016u32 as i32)], None, None) }
/// 0079d4e0: 第1(0x16,0xffff0017), 第2(0x10,0xffff0017)
pub fn goal_79d4e0() -> GoalDraft { build(&[(0, 0x16, 0xffff0017u32 as i32), (1, 0x10, 0xffff0017u32 as i32)], None, None) }
/// 0079d560: 第1(0x13,1), 第2(1,4), 追加フィールド=1
pub fn goal_79d560() -> GoalDraft { build(&[(0, 0x13, 1), (1, 1, 4)], None, Some(1)) }
/// 0079d6e0: 第1(2,7), 第2(1,7)
pub fn goal_79d6e0() -> GoalDraft { build(&[(0, 2, 7), (1, 1, 7)], None, None) }
/// 00796d50: 前提(8,0), 前提(7,0), 効果(11,3), 効果(10,3), 費用(9,1)
pub fn goal_796d50() -> GoalDraft { build(&[(0, 8, 0), (0, 7, 0), (1, 11, 3), (1, 10, 3), (2, 9, 1)], None, None) }
/// 007976d0: 前提(18,17), 効果(10,-65512), 費用(3,0)
pub fn goal_7976d0() -> GoalDraft { build(&[(0, 18, 17), (1, 10, -65512), (2, 3, 0)], None, None) }
/// 007964e0: 必須(3,0), 効果(5,1), 効果(6,0), 効果(11,1), 効果(10,1), 結果(0,1)
pub fn goal_7964e0() -> GoalDraft { build(&[(0, 3, 0), (1, 5, 1), (1, 6, 0), (1, 11, 1), (1, 10, 1), (2, 0, 1)], None, None) }
/// 007969b0: 第1(18,17), 第1(3,0), 第1(18,18), 第2(11,2), 第2(10,2), 第2(1,1), 効果(0,1)
pub fn goal_7969b0() -> GoalDraft { build(&[(0, 18, 17), (0, 3, 0), (0, 18, 18), (1, 11, 2), (1, 10, 2), (1, 1, 1), (2, 0, 1)], None, None) }
/// 00797840: 行動(1,3), 効果(6,0)
pub fn goal_797840() -> GoalDraft { build(&[(0, 1, 3), (1, 6, 0)], None, None) }
/// 007978b0: 効果(6,0) のみ（基底初期化の後）
pub fn goal_7978b0() -> GoalDraft { build(&[(0, 6, 0)], None, None) }
/// 00797940: 行動(1,12), 効果(15,0)
pub fn goal_797940() -> GoalDraft { build(&[(0, 1, 12), (1, 15, 0)], None, None) }
/// 00797b50: 行動(13,-1), 効果(16,-1)
pub fn goal_797b50() -> GoalDraft { build(&[(0, 13, -1), (1, 16, -1)], None, None) }
/// 00797a50: 行動(1,-1), 効果(13,-1)
pub fn goal_797a50() -> GoalDraft { build(&[(0, 1, -1), (1, 13, -1)], None, None) }
/// 007975a0: 第1(12,-1), 第3(11,-1), 第3(10,-1)
pub fn goal_7975a0() -> GoalDraft { build(&[(0, 12, -1), (2, 11, -1), (2, 10, -1)], None, None) }
/// 00797c50: 第1(3,0), 第2(1,0), 第3(6,0), 第3(5,1)
pub fn goal_797c50() -> GoalDraft { build(&[(0, 3, 0), (1, 1, 0), (2, 6, 0), (2, 5, 1)], None, None) }
/// 00797480: 第1(12,-1), 第1(10,6), 効果(11,-1), 効果(10,-1)
pub fn goal_797480() -> GoalDraft { build(&[(0, 12, -1), (0, 10, 6), (1, 11, -1), (1, 10, -1)], None, None) }
/// 00797d60: 領域0c(1,10), 領域14(0x11,-1)
pub fn goal_797d60() -> GoalDraft { build(&[(0, 1, 10), (1, 0x11, -1)], None, None) }

/// 00797ce0: 基底初期化＋メンバ初期化子 第1=(3,0), 第2=(1,13), 第3=(5,1)。
/// 登録呼び出しではなく初期化子であるため calls ではなく init_pairs に記録する。
pub fn action_init_797ce0() -> [(i32, i32); 3] { [(3, 0), (1, 13), (5, 1)] }

/// 00794d00 ビーム投射物コンストラクタ: 基底初期化, flags=0x3f, ポインタ消去シーム。
#[derive(Clone, Debug, PartialEq)]
pub struct BeamDraft { pub flags: u32, pub pointer_cleared: bool, pub beam: Option<i32> }
/// 00794d00 の本体
pub fn beam_794d00() -> BeamDraft { BeamDraft { flags: 0x3f, pointer_cleared: true, beam: None } }
/// 00794da0: 基底初期化, flags=0x3f, beam=0
pub fn beam_794da0() -> BeamDraft { BeamDraft { flags: 0x3f, pointer_cleared: false, beam: Some(0) } }

/// 007929a0: m10 = 新規idシーム, a=b=c=0
#[derive(Clone, Debug, PartialEq)]
pub struct IdDraft3 { pub m10: i32, pub a: i32, pub b: i32, pub c: i32 }
/// 007929a0 の本体
pub fn id_draft_7929a0(new_id: i32) -> IdDraft3 { IdDraft3 { m10: new_id, a: 0, b: 0, c: 0 } }
/// 007941a0: unk10 = 新規idシーム, unk04=unk08=unk0c=0
pub fn id_draft_7941a0(new_id: i32) -> IdDraft3 { IdDraft3 { m10: new_id, a: 0, b: 0, c: 0 } }
/// 007983b0: 位置=全局シーム値, 0C=0, 10=0, 14=-1, 18=0.0, 1C=0
#[derive(Clone, Debug, PartialEq)]
pub struct PosDraft { pub pos: [f32; 4], pub f0c: i32, pub f10: i32, pub f14: i32, pub f18: f32, pub f1c: i32 }
/// 007983b0 の本体
pub fn pos_draft_7983b0(global_pos: [f32; 4]) -> PosDraft {
    PosDraft { pos: global_pos, f0c: 0, f10: 0, f14: -1, f18: 0.0, f1c: 0 }
}
/// 00798380: value=全局シーム値, unk0c=0（this を返す側は呼び出し側の責務）
pub fn pos_draft_798380(global_val: [f32; 4]) -> ([f32; 4], i32) { (global_val, 0) }
/// 0079e580: v=全局シーム値, a10=0
pub fn pos_draft_79e580(global_val: i32) -> (i32, i32) { (global_val, 0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn goal_sequences() {
        assert_eq!(goal_79d660().calls, vec![(0, 19, 3), (1, 17, 15)]);
        assert_eq!(goal_79d660().kind, Some(3));
        assert_eq!(goal_79d760().kind, Some(4));
        assert_eq!(goal_79d5e0().kind, Some(2));
        assert_eq!(goal_79d320().calls, vec![(0, 14, 1), (0, 15, 0), (1, 14, 0)]);
        assert_eq!(goal_79d3b0().calls.len(), 4);
        assert_eq!(goal_796d50().calls, vec![(0, 8, 0), (0, 7, 0), (1, 11, 3), (1, 10, 3), (2, 9, 1)]);
        assert_eq!(goal_7976d0().calls[1], (1, 10, -65512));
        assert_eq!(goal_7969b0().calls.len(), 7);
        assert_eq!(goal_7975a0().calls, vec![(0, 12, -1), (2, 11, -1), (2, 10, -1)]);
        assert_eq!(goal_79d560().extra, Some(1));
        assert_eq!(action_init_797ce0(), [(3, 0), (1, 13), (5, 1)]);
    }
    #[test]
    fn beam_and_ids() {
        assert_eq!(beam_794d00().flags, 0x3f); assert!(beam_794d00().pointer_cleared);
        assert_eq!(beam_794da0().beam, Some(0));
        assert_eq!(id_draft_7929a0(77), IdDraft3 { m10: 77, a: 0, b: 0, c: 0 });
        let p = pos_draft_7983b0([1.0, 2.0, 3.0, 4.0]);
        assert_eq!(p.f14, -1); assert_eq!(p.f18, 0.0);
    }
}
