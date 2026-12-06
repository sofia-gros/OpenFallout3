//! 制約付き系の衝突フィルタの下書き（対象クレート: fo3_physics）。
//!
//! 二つの衝突可能体について、子フィルタ・剛体の有無・制約一覧を順に調べ、
//! 既に制約で結ばれたペアの衝突を無効化する判定を再現する。
//! 宣言のみで本体のない 5 行は保留（本モジュールには含めない）。

/// 衝突可能体を表す不透明な識別子。
pub type CollidableId = u64;
/// 剛体を表す不透明な識別子。
pub type BodyId = u64;

/// 制約インスタンスの要約。
#[derive(Clone, Copy)]
pub struct ConstraintSummary {
    /// 制約データ種別（11 は対象外種別）。
    pub data_type: i32,
    /// 端点 A の実体。
    pub entity_a: BodyId,
    /// 端点 B の実体。
    pub entity_b: BodyId,
}

/// フィルタ判定に必要な外部参照のシーム。
pub trait FilterWorld {
    /// 衝突可能体から剛体を得る（無ければ None）。
    fn rigid_body_of(&self, c: CollidableId) -> Option<BodyId>;
    /// 実体の制約数（順序比較にも使う）。
    fn constraint_count(&self, body: BodyId) -> i32;
    /// 実体の i 番目の制約（無ければ None）。
    fn constraint_at(&self, body: BodyId, i: i32) -> Option<ConstraintSummary>;
    /// 子フィルタが衝突を許可するかどうか。
    fn child_filter_allows(&self, a: CollidableId, b: CollidableId) -> bool;
}

/// 制約フィルタ本体: 子フィルタがあるかどうかだけを持つ。
pub struct ConstraintCollisionFilter {
    /// 子フィルタの有無。
    pub has_child_filter: bool,
}

impl ConstraintCollisionFilter {
    /// 制約衝突判定: 子フィルタが拒否すれば false、剛体が欠ければ true、
    /// 制約数の少ない側を A として、その制約一覧に相手が含まれ種別が 11 以外なら false、
    /// 最後まで見つからなければ true。
    pub fn is_collision_enabled(&self, world: &dyn FilterWorld, a: CollidableId, b: CollidableId) -> bool {
        let body_a = world.rigid_body_of(a);
        let body_b = world.rigid_body_of(b);
        if self.has_child_filter && !world.child_filter_allows(a, b) {
            return false;
        }
        let (Some(body_a), Some(body_b)) = (body_a, body_b) else {
            return true;
        };
        let swap = world.constraint_count(body_a) > world.constraint_count(body_b);
        let (entity_a, entity_b) = if swap { (body_b, body_a) } else { (body_a, body_b) };
        let num = world.constraint_count(entity_a);
        for i in 0..num {
            if let Some(c) = world.constraint_at(entity_a, i) {
                if c.data_type != 11 && (c.entity_a == entity_b || c.entity_b == entity_b) {
                    return false;
                }
            }
        }
        true
    }
}

/// 委譲コールバックによるフィルタ評価: 委譲が無ければ許可、
/// あればコールバック結果（引数順を入れ替えて渡す）が 0 でない場合に許可。
pub fn evaluate_with_delegate(delegate: Option<&dyn Fn(i32, i32, i32, i32, i32) -> i32>, args: [i32; 5]) -> bool {
    match delegate {
        None => true,
        Some(cb) => cb(args[4], args[0], args[1], args[2], args[3]) != 0,
    }
}

/// 7 引数フィルタ委譲: フィルタが無ければ許可、あれば委譲先の判定を返す。
pub fn filter_allows_7(filter: Option<&dyn Fn(u64, u64, u64, u64, u64, u64, u64) -> bool>, args: [u64; 7]) -> bool {
    match filter {
        None => true,
        Some(f) => f(args[0], args[1], args[2], args[3], args[4], args[5], args[6]),
    }
}

/// 4 引数フィルタ委譲: フィルタが無ければ許可、あれば委譲先の判定を返す。
pub fn filter_allows_4(filter: Option<&dyn Fn(u64, u64, u64, u64) -> bool>, args: [u64; 4]) -> bool {
    match filter {
        None => true,
        Some(f) => f(args[0], args[1], args[2], args[3]),
    }
}

/// ワールド所属フィルタ: ワールドが無ければ許可、あればワールド側フィルタの判定を返す。
pub fn in_world_filter(world_filter: Option<&dyn Fn(u64, u64) -> bool>, a: u64, b: u64) -> bool {
    match world_filter {
        None => true,
        Some(f) => f(a, b),
    }
}

/// 破棄コールバック: 所有者の種別が 11 でなければ、対象同士から得たオブジェクトへ後処理を呼ぶ。
pub fn destroy_callback(
    owner_type: i32,
    field_a: u64,
    field_b: u64,
    call_a: &dyn Fn(u64, u64) -> Option<u64>,
    call_b: &mut dyn FnMut(u64),
) {
    if owner_type != 11 {
        // フィールドは +0x10 ずらした先を渡す相当（識別子レベルでは加算で表現）。
        if let Some(obj) = call_a(field_a.wrapping_add(0x10), field_b.wrapping_add(0x10)) {
            call_b(obj);
        }
    }
}

/// 静的オブジェクトへの参照を返す（識別子をそのまま返すシーム表現）。
pub fn static_object_ref(id: u64) -> u64 {
    id
}

/// オブジェクト破棄: 基礎破棄シームを呼び、フラグの bit0 が立っていれば
/// アロケータシームで解放し、最後に自身を返す。
pub fn destroying_delete(flags: u32, base_destroy: &mut dyn FnMut(), allocator_free: &mut dyn FnMut()) -> bool {
    base_destroy();
    if flags & 1 != 0 {
        allocator_free();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    struct World {
        bodies: [Option<BodyId>; 2],
        counts: [i32; 2],
        constraints: Vec<ConstraintSummary>,
        child_allows: bool,
    }
    impl FilterWorld for World {
        fn rigid_body_of(&self, c: CollidableId) -> Option<BodyId> {
            self.bodies[c as usize]
        }
        fn constraint_count(&self, body: BodyId) -> i32 {
            self.counts[body as usize]
        }
        fn constraint_at(&self, _b: BodyId, i: i32) -> Option<ConstraintSummary> {
            self.constraints.get(i as usize).copied()
        }
        fn child_filter_allows(&self, _a: CollidableId, _b: CollidableId) -> bool {
            self.child_allows
        }
    }

    #[test]
    fn missing_body_allows() {
        let w = World { bodies: [None, Some(1)], counts: [0, 0], constraints: vec![], child_allows: true };
        let f = ConstraintCollisionFilter { has_child_filter: false };
        assert!(f.is_collision_enabled(&w, 0, 1));
    }

    #[test]
    fn child_filter_denies() {
        let w = World { bodies: [Some(0), Some(1)], counts: [0, 0], constraints: vec![], child_allows: false };
        let f = ConstraintCollisionFilter { has_child_filter: true };
        assert!(!f.is_collision_enabled(&w, 0, 1));
    }

    #[test]
    fn existing_constraint_denies_except_type11() {
        let w = World {
            bodies: [Some(0), Some(1)],
            counts: [1, 5],
            constraints: vec![ConstraintSummary { data_type: 3, entity_a: 0, entity_b: 1 }],
            child_allows: true,
        };
        let f = ConstraintCollisionFilter { has_child_filter: false };
        assert!(!f.is_collision_enabled(&w, 0, 1));
        let w2 = World {
            bodies: [Some(0), Some(1)],
            counts: [1, 5],
            constraints: vec![ConstraintSummary { data_type: 11, entity_a: 0, entity_b: 1 }],
            child_allows: true,
        };
        assert!(f.is_collision_enabled(&w2, 0, 1));
    }

    #[test]
    fn delegate_none_allows() {
        assert!(evaluate_with_delegate(None, [1, 2, 3, 4, 5]));
        assert!(!evaluate_with_delegate(Some(&|_, _, _, _, _| 0), [1, 2, 3, 4, 5]));
    }
}
