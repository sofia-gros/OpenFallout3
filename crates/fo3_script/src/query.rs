//! Single query evaluator. Hex VAs in comments are evidence anchors.
//! Canon layout (verified in MAPPING.md): Valid at ops offset 0x100,
//! child pointer at object offset 0x60, Get at child-ops offset 0x388,
//! thread-local logging byte at offset 0x250.

// 0x00513570: *result = 0; if object && Valid(object): if Get(child) == compared
// { *result = 1 }; if logging { log(*result) }; return true (always).
pub struct QueryObject {
    /// Seam for the Valid virtual call (ops slot 0x100).
    pub valid: bool,
    /// Seam for the Get virtual call (child-ops slot 0x388): the identity it
    /// returns, compared for equality only. None models a missing child,
    /// which canon leaves undefined (see MAPPING.md).
    pub child_get: Option<u64>,
}

pub fn eval_00513570(
    object: Option<&QueryObject>,
    compared: u64,
    _unused_param: u64,
    logging: bool,
    log: &mut Vec<f64>,
    get_calls: &mut u32,
) -> (bool, f64) {
    let mut result = 0.0f64;
    if let Some(object) = object {
        if object.valid {
            *get_calls += 1;
            if object.child_get == Some(compared) {
                result = 1.0;
            }
            if logging {
                log.push(result);
            }
        }
    }
    (true, result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        object: Option<&QueryObject>,
        compared: u64,
        logging: bool,
    ) -> ((bool, f64), Vec<f64>, u32) {
        let mut log = Vec::new();
        let mut calls = 0u32;
        let out = eval_00513570(object, compared, 0, logging, &mut log, &mut calls);
        (out, log, calls)
    }

    #[test]
    fn e1_null_object() {
        let (out, log, calls) = run(None, 42, true);
        assert_eq!(out, (true, 0.0));
        assert_eq!(calls, 0);
        assert!(log.is_empty());
    }

    #[test]
    fn e2_invalid_object() {
        let obj = QueryObject { valid: false, child_get: Some(42) };
        let (out, log, calls) = run(Some(&obj), 42, true);
        assert_eq!(out, (true, 0.0));
        assert_eq!(calls, 0);
        assert!(log.is_empty());
    }

    #[test]
    fn e3_valid_match_logging() {
        let obj = QueryObject { valid: true, child_get: Some(42) };
        let (out, log, calls) = run(Some(&obj), 42, true);
        assert_eq!(out, (true, 1.0));
        assert_eq!(calls, 1);
        assert_eq!(log, vec![1.0]);
    }

    #[test]
    fn e4_valid_mismatch_logging() {
        let obj = QueryObject { valid: true, child_get: Some(42) };
        let (out, log, calls) = run(Some(&obj), 7, true);
        assert_eq!(out, (true, 0.0));
        assert_eq!(calls, 1);
        assert_eq!(log, vec![0.0]);
    }

    #[test]
    fn e5_valid_match_no_logging() {
        let obj = QueryObject { valid: true, child_get: Some(42) };
        let (out, log, calls) = run(Some(&obj), 42, false);
        assert_eq!(out, (true, 1.0));
        assert_eq!(calls, 1);
        assert!(log.is_empty());
    }

    #[test]
    fn e6_valid_mismatch_no_logging() {
        let obj = QueryObject { valid: true, child_get: Some(42) };
        let (out, log, calls) = run(Some(&obj), 7, false);
        assert_eq!(out, (true, 0.0));
        assert_eq!(calls, 1);
        assert!(log.is_empty());
    }
}
