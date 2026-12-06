use crate::reatk_b1_5a0000::av_table::AV_REGISTRATIONS;
use fo3_gamebryo_core::reatk_b1_5a0000::measured_b_005a2f20::{register_actor_value, ActorValueInfo};

// ---- 0x005a3000: register all actor values -----------------------------------------
// One-time registration guarded by a global flag (seam bool); data table in
// av_table.rs. Enum-name sets run only when the slot exists after registering.
// canon order note: registrations execute in the body's exact call order,
// which is the table order above (index order is NOT sorted in canon).
// 0x005a3000
pub fn register_all_actor_values<S: FnMut(usize, &[&str])>(
    done: &mut bool,
    registry: &mut Vec<Option<ActorValueInfo>>,
    mut set_enum_names: S,
) {
    if *done {
        return;
    }
    for row in AV_REGISTRATIONS {
        register_actor_value(
            registry,
            row.index,
            row.section,
            row.flags,
            row.derived,
            row.mapping,
            row.callback,
            row.values.len() as i32,
            row.values,
        );
        if registry[row.index].is_some() && !row.enum_names.is_empty() {
            set_enum_names(row.index, row.enum_names);
        }
    }
    *done = true;
}
