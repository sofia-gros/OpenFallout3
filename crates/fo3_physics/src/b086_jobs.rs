//! ジョブ投入・入力組み立て・複製フローなど、外部システム依存の強い行の下書き。
//! 計算として切り出せる部分を着地させ、残部は名前つきシームとして明示する。
use crate::b086_vec::Vec4;

/// ヤコビアン構築タスクからの入力組み立て（G031:23 の中核コピー）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct JacobianInput {
    /// 原子情報への識別値。
    pub atom_infos: u32,
    /// 原子情報数。
    pub num_atom_infos: i32,
    /// 蓄積器への識別値。
    pub accumulators: u32,
    /// スキーマへの識別値。
    pub schemas: u32,
    /// 次タスクのスキーマ。
    pub schemas_of_next: u32,
    /// 次タスク。
    pub next_task: u32,
    /// goto 付き終了フラグ（次タスクがある場合のみ真になる合成値）。
    pub finish_with_goto: bool,
}
/// タスクの各欄を入力へ順に写し、最後に goto フラグを合成する。
pub fn assemble_jacobian_input(task: &JacobianInput, job_finish_flag: bool) -> JacobianInput {
    let mut input = *task;
    input.finish_with_goto = job_finish_flag && task.next_task != 0;
    input
}

/// タスクヘッダ転送（G031:25 の中核）：ジョブと全エンティティとヘッダ自体を構築シームへ渡す順序。
pub trait JacobianTaskBuild {
    /// 構築呼出し。
    fn build(&mut self, job_id: u32, entities: u32, header: u32);
    /// 生成フラグを立てる。
    fn mark_created(&mut self);
}
/// 構築を呼び、生成フラグを立てる。
pub fn build_jacobian_task<B: JacobianTaskBuild>(b: &mut B, job_id: u32, entities: u32, header: u32) {
    b.build(job_id, entities, header);
    b.mark_created();
}

/// ディスパッチ入力の展開（G031:41 の中核コピー）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DispatchInput {
    /// 右値。
    pub right: u32,
    /// 文脈。
    pub context: u32,
    /// 追加値。
    pub extra: u32,
    /// 左値。
    pub left: u32,
}
/// 入力レコードから right/context/extra/left の順に取り出す順序を写す。
pub fn unpack_dispatch_input(raw: &[u32; 4]) -> DispatchInput {
    DispatchInput { right: raw[0], context: raw[1], extra: raw[2], left: raw[3] }
}

/// 参照取得→無ければ複製という流れ（G031:82 の中核分岐）。
pub trait LookupOrClone {
    /// キーで参照を引く。無ければ 0。
    fn lookup(&mut self, key: i32) -> u32;
    /// 複製元を作る。
    fn make_source(&mut self, key: i32) -> u32;
    /// 複製を実行する。
    fn clone_from(&mut self, source: u32) -> u32;
}
/// 引けた、または代替フラグが無ければ即返す。無ければ複製して返す。
pub fn lookup_or_clone<L: LookupOrClone>(ops: &mut L, key: i32, has_fallback: bool) -> u32 {
    let result = ops.lookup(key);
    if result != 0 || !has_fallback { return result; }
    let source = ops.make_source(key);
    if source != 0 { let _ = ops.clone_from(source); }
    source
}

/// レコード複製のバイト数計算（G031:69 の中核）：件数×レコードサイズ。
pub fn clone_bytes(count: i32, record_size: usize) -> usize {
    if count <= 0 { 0 } else { (count as usize) * record_size }
}

/// 三角形側面テストのマスク合成（G031:103 の中核）。
/// テスト結果ベクトルの負成分マスク（xyz のみ）を返し、向き反転要否は呼び出し側が判定する。
pub fn triangle_side_mask(tested: Vec4) -> u32 {
    let m = (if tested.v[0] < 0.0 {1} else {0}) | (if tested.v[1] < 0.0 {2} else {0}) | (if tested.v[2] < 0.0 {4} else {0}) | (if tested.v[3] < 0.0 {8} else {0});
    m & 0x7
}
/// 向き反転条件：マスクが全 xyz ビットで、法線と頂点差の内積が負なら反転する（G031:103）。
pub fn should_flip_orientation(mask: u32, orient: i32, normal: Vec4, diff: Vec4) -> bool {
    orient != 0 && mask == 0x7 && normal.dot3(diff) < 0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jacobian_goto() {
        let t = JacobianInput { next_task: 5, ..Default::default() };
        assert!(assemble_jacobian_input(&t, true).finish_with_goto);
        assert!(!assemble_jacobian_input(&t, false).finish_with_goto);
        let t2 = JacobianInput { next_task: 0, ..Default::default() };
        assert!(!assemble_jacobian_input(&t2, true).finish_with_goto);
    }
    #[test]
    fn clone_bytes_case() { assert_eq!(clone_bytes(3, 16), 48); assert_eq!(clone_bytes(0, 16), 0); assert_eq!(clone_bytes(-1, 16), 0); }
    #[test]
    fn flip_cond() {
        assert!(should_flip_orientation(0x7, 1, Vec4::new(0.0,0.0,1.0,0.0), Vec4::new(0.0,0.0,-2.0,0.0)));
        assert!(!should_flip_orientation(0x3, 1, Vec4::new(0.0,0.0,1.0,0.0), Vec4::new(0.0,0.0,-2.0,0.0)));
        assert!(!should_flip_orientation(0x7, 0, Vec4::new(0.0,0.0,1.0,0.0), Vec4::new(0.0,0.0,-2.0,0.0)));
    }
    #[test]
    fn side_mask() { assert_eq!(triangle_side_mask(Vec4::new(-1.0, 1.0, -1.0, -1.0)), 0x5); }
}
