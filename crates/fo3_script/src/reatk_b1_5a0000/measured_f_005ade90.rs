// ---- 0x005ade90: condition list evaluation -----------------------------------------
// Trace transcribed control-flow-for-control-flow from the canon body.
// Each list node holds one condition; a condition with flag bit 0 set opens
// an OR group that runs until a condition without the bit closes it.
pub struct Condition {
    pub cond_type: i32,
    pub flags: u32,
}

pub trait ConditionSeams {
    fn eval_condition(&mut self, index: usize, deferred: &mut bool) -> bool;
    // canon replaces the evaluation object with its substitute when one exists
    fn replace_object(&mut self);
}

// 0x005ade90
pub fn evaluate_conditions<S: ConditionSeams>(
    conditions: &[Condition],
    limited: bool,
    deferred: &mut bool,
    seams: &mut S,
) -> bool {
    if conditions.is_empty() {
        *deferred = false;
        return true;
    }
    let mut result = false;
    let mut passed = true;
    let mut in_group = false;
    let mut group_deferred = false;
    let mut group_failed = false;
    *deferred = false;
    let mut failed = false;
    seams.replace_object();
    let mut current = 0usize;
    loop {
        if current >= conditions.len() {
            break;
        }
        let condition = &conditions[current];
        let mut skip = false;
        if limited {
            let t = condition.cond_type;
            if t < 0x44 || (t > 0x48 && t != 0x174) {
                skip = true;
            }
        }
        let mut item_deferred = false;
        if !in_group {
            if condition.flags & 1 == 0 {
                if skip {
                    result = true;
                } else {
                    result = seams.eval_condition(current, &mut item_deferred);
                }
                passed = passed && result;
                if item_deferred {
                    *deferred = true;
                } else if !result {
                    failed = true;
                }
            } else {
                result = seams.eval_condition(current, &mut item_deferred);
                in_group = true;
                group_failed = false;
                group_deferred = item_deferred;
                if !item_deferred && !result {
                    group_failed = true;
                }
            }
        } else {
            if !result {
                if skip {
                    result = skip;
                } else {
                    result = seams.eval_condition(current, &mut item_deferred);
                }
                group_deferred = group_deferred || item_deferred;
                if !item_deferred && !result {
                    group_failed = true;
                }
            }
            if condition.flags & 1 == 0 {
                in_group = false;
                passed = passed && result;
                if !passed {
                    if group_deferred && !group_failed {
                        *deferred = true;
                    } else {
                        failed = true;
                    }
                }
            }
        }
        if !passed && !in_group && !*deferred {
            break;
        }
        current += 1;
        if current >= conditions.len() {
            break;
        }
    }
    if in_group {
        passed = passed && result;
        if !passed {
            if group_deferred && !group_failed {
                *deferred = true;
            } else {
                failed = true;
            }
        }
    }
    if passed || failed {
        *deferred = false;
    }
    passed
}

