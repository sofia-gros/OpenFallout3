//! B043: ワールド操作キューのディスパッチ（台帳 G028 行群）。

/// ワールド操作の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldOperationKind {
    /// エンティティ追加。
    EntityAdd,
    /// エンティティ除去。
    EntityRemove,
    /// 剛体のモーション種別設定。
    RigidBodySetMotionType,
    /// ワールドオブジェクトの形状設定。
    WorldObjectSetShape,
    /// エンティティ一括追加。
    EntityBatchAdd,
    /// エンティティ一括除去。
    EntityBatchRemove,
    /// 制約追加。
    ConstraintAdd,
    /// 制約除去。
    ConstraintRemove,
    /// アクション追加。
    ActionAdd,
    /// アクション除去。
    ActionRemove,
    /// ファントム追加。
    PhantomAdd,
    /// ファントム除去。
    PhantomRemove,
    /// ファントム一括追加。
    PhantomBatchAdd,
    /// ファントム一括除去。
    PhantomBatchRemove,
    /// エンティティのブロードフェーズ更新。
    EntityUpdateBroadPhase,
    /// ファントムのブロードフェーズ更新。
    PhantomUpdateBroadPhase,
    /// エンティティのフィルタ更新。
    UpdateFilterEntity,
    /// ファントムのフィルタ更新。
    UpdateFilterPhantom,
    /// ワールドのフィルタ更新。
    UpdateFilterWorld,
    /// 移動済みボディ情報の更新。
    UpdateMovedBodyInfo,
    /// 剛体の位置と回転の設定。
    RigidBodySetPositionAndRotation,
    /// 剛体の線形速度の設定。
    RigidBodySetLinearVelocity,
    /// 剛体の角速度の設定。
    RigidBodySetAngularVelocity,
    /// 剛体への線形インパルス。
    RigidBodyApplyLinearImpulse,
    /// 剛体への点インパルス。
    RigidBodyApplyPointImpulse,
    /// 剛体への角インパルス。
    RigidBodyApplyAngularImpulse,
    /// 領域の有効化。
    ActivateRegion,
    /// エンティティの有効化。
    ActivateEntity,
    /// エンティティの無効化。
    DeactivateEntity,
    /// 一括再積分と再衝突。
    EntityBatchReintegrateAndRecollide,
    /// ユーザーコールバック。
    UserCallback,
}

/// ワールド操作キュー: 保留操作を盗み取り、島マージを処理してから
/// 保留操作を順にディスパッチする。処理中に積まれた操作は再帰的に処理する。
#[derive(Clone, Debug, Default)]
pub struct WorldOperationQueue {
    /// 保留中の操作（対象 id 付き）。
    pub pending: Vec<(WorldOperationKind, u32)>,
    /// 島マージ候補（エンティティ id ペア）。
    pub island_merges: Vec<(u32, u32)>,
    /// ワールド側の保留数カウンタ。
    pub world_pending_count: i32,
}

impl WorldOperationQueue {
    /// 保留操作を全て実行する。
    ///
    /// `entity_in_world` は対象が自ワールドに属するかの問い合わせシーム、
    /// `dispatch` は個別操作の実行シーム。ガード条件はここで評価する。
    pub fn execute_pending(
        &mut self,
        entity_in_world: &dyn Fn(u32) -> bool,
        entity_has_owner: &dyn Fn(u32) -> bool,
        dispatch: &mut dyn FnMut(WorldOperationKind, u32),
        merge_islands: &mut dyn FnMut(u32, u32),
    ) {
        let stolen = std::mem::take(&mut self.pending);
        self.world_pending_count += 1;
        if !self.island_merges.is_empty() {
            self.island_merges.sort();
            while let Some((a, b)) = self.island_merges.pop() {
                if entity_in_world(a) && entity_in_world(b) {
                    merge_islands(a, b);
                }
            }
        }
        for (kind, id) in stolen {
            let allowed = match kind {
                WorldOperationKind::EntityAdd
                | WorldOperationKind::PhantomAdd
                | WorldOperationKind::ActionAdd => !entity_in_world(id),
                WorldOperationKind::EntityRemove
                | WorldOperationKind::PhantomRemove
                | WorldOperationKind::EntityUpdateBroadPhase
                | WorldOperationKind::PhantomUpdateBroadPhase
                | WorldOperationKind::UpdateFilterEntity
                | WorldOperationKind::UpdateFilterPhantom
                | WorldOperationKind::DeactivateEntity => entity_in_world(id),
                WorldOperationKind::ConstraintAdd => !entity_has_owner(id),
                WorldOperationKind::ConstraintRemove
                | WorldOperationKind::ActionRemove => entity_has_owner(id),
                _ => true,
            };
            if allowed {
                dispatch(kind, id);
            }
        }
        if !self.pending.is_empty() {
            self.execute_pending(entity_in_world, entity_has_owner, dispatch, merge_islands);
        }
        self.pending.clear();
        self.world_pending_count -= 1;
    }
}

/// 連続シミュレーションの処理済み管理。
///
/// 島のエンティティ数で処理済み配列を作り、対象エンティティを処理済みにし、
/// 同じ島で未処理の相手との項目だけを処理シームへ渡す。
/// 戻り値: 処理した (エンティティ番号, 項目番号) の列。
pub fn continuous_process_entries(
    island_num_entities: usize,
    entities: &[(usize, &[(usize, usize, bool)])], // (保存番号, [(相手保存番号, 項目番号, 同じ島か)])
    process: &mut dyn FnMut(usize, usize),
) -> Vec<(usize, usize)> {
    let mut processed = vec![false; island_num_entities];
    let mut done = Vec::new();
    for (storage_index, entries) in entities {
        processed[*storage_index] = true;
        for (partner_index, entry_index, same_island) in entries.iter() {
            if *same_island && processed[*partner_index] {
                continue;
            }
            process(*storage_index, *entry_index);
            done.push((*storage_index, *entry_index));
        }
    }
    done
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operation_queue_guards() {
        let mut q = WorldOperationQueue::default();
        q.pending = vec![
            (WorldOperationKind::EntityAdd, 1),
            (WorldOperationKind::EntityRemove, 2),
            (WorldOperationKind::UserCallback, 3),
        ];
        let in_world = |id: u32| id == 2;
        let has_owner = |_id: u32| false;
        let mut dispatched = Vec::new();
        let mut dispatch = |k: WorldOperationKind, id: u32| dispatched.push((k, id));
        let mut merge = |_a: u32, _b: u32| {};
        q.execute_pending(&in_world, &has_owner, &mut dispatch, &mut merge);
        // 追加は未所属の 1 のみ、除去は所属する 2 のみ、コールバックは常時
        assert_eq!(
            dispatched,
            vec![
                (WorldOperationKind::EntityAdd, 1),
                (WorldOperationKind::EntityRemove, 2),
                (WorldOperationKind::UserCallback, 3),
            ]
        );
        assert_eq!(q.world_pending_count, 0);
    }

    #[test]
    fn continuous_skips_processed_partners() {
        let entities: [(usize, &[(usize, usize, bool)]); 2] = [
            (0, &[(1, 10, true)]),
            (1, &[(0, 11, true), (0, 12, false)]),
        ];
        let mut calls = Vec::new();
        let mut process = |e: usize, i: usize| calls.push((e, i));
        let done = continuous_process_entries(2, &entities, &mut process);
        // (0,10): 相手1は未処理なので処理。(1,11): 相手0は処理済みで同じ島なのでスキップ。(1,12): 違う島なので処理。
        assert_eq!(done, vec![(0, 10), (1, 12)]);
        assert_eq!(calls, done);
    }
}
