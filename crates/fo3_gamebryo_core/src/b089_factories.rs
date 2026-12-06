//! 構築して返すだけの生成関数の下書き群。各生成関数は新しい対象を構築し、その所有権を返す。

macro_rules! factory {
    ($name:ident, $func:ident) => {
        /// 生成対象の型。
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $name;
        /// 新しい対象を構築して返す。
        pub fn $func() -> Box<$name> { Box::new($name) }
    };
}
factory!(Cc1290Object, create_cc1290_object);
factory!(RefObject24, create_ref_object24);
factory!(DerivedStandin, create_derived_standin);
factory!(PhysicsElement, create_physics_element);
factory!(DerivedStandin2, create_derived_standin2);
factory!(Cc42a0Object, create_cc42a0_object);
factory!(SpawnedObjectFirst, create_spawned_object_first);
factory!(Derived5130, create_derived5130);
factory!(Cc5930Object, create_cc5930_object);
factory!(Cc60b0Object, create_cc60b0_object);
factory!(Object7500, create_object7500);
factory!(Object8520, create_object8520);
factory!(SpawnedObjectSecond, create_spawned_object_second);
factory!(BvTreeShape, create_bv_tree_shape);
factory!(Ccaa80Object, create_ccaa80_object);
factory!(TargetObject, create_target_object);
factory!(FunObject, create_fun_object);
factory!(RefObject20, create_ref_object20);
factory!(Cce990Object, create_cce990_object);
factory!(PackedObject, create_packed_object);
factory!(D100Object, create_d100_object);

/// 基底型として返される生成対象。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bd70Object;
/// 基底型ポインタ相当として新しい対象を構築して返す。
pub fn create_bd70_object() -> Box<Bd70Object> { Box::new(Bd70Object) }

/// 固定文字列が割り当てられる生成対象。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FixedStringObject {
    /// 固定文字列の割り当てが完了したか。
    pub fixed_string_assigned: bool,
}
/// 新しい対象を構築し、固定文字列割り当てシームを呼んでから返す。
pub fn create_object_with_global(assign_fixed_string: impl FnOnce(&mut FixedStringObject)) -> Box<FixedStringObject> {
    let mut value = Box::new(FixedStringObject::default());
    assign_fixed_string(&mut value);
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn factories_return_fresh() {
        assert_eq!(*create_cc1290_object(), Cc1290Object);
        assert_eq!(*create_physics_element(), PhysicsElement);
        assert_eq!(*create_bv_tree_shape(), BvTreeShape);
        assert_eq!(*create_packed_object(), PackedObject);
        assert_eq!(*create_bd70_object(), Bd70Object);
    }
    #[test] fn with_global_assigns_before_return() {
        let obj = create_object_with_global(|o| o.fixed_string_assigned = true);
        assert!(obj.fixed_string_assigned);
    }
}
