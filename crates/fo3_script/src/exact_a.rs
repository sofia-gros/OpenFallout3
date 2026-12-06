// Exact small-body condition functions. Canon addresses in comments: 0x00514740, 0x00512c90.

pub trait FormView {
    fn valid(&self) -> bool;
    fn process_object_base(&self) -> Option<u32>; // None: no process/object
    fn list_contains(&self, base: u32) -> bool; // seam callee at 0x00544690
}

// 0x00514740
pub fn is_base_form_match(
    actor: Option<&dyn FormView>,
    form: Option<(u8, u32)>, // (type, form id)
    print_flag: bool,
    log: &mut Vec<f64>,
    result: &mut f64,
) -> bool {
    *result = 0.0;
    if let Some(a) = actor {
        if a.valid() {
            if let Some((ty, form_id)) = form {
                if let Some(base) = a.process_object_base() {
                    if ty == 0x27 {
                        if base == form_id {
                            *result = 1.0;
                        }
                    } else if ty == 0x55 {
                        if a.list_contains(base) {
                            *result = 1.0;
                        }
                    }
                }
            }
        }
    }
    if print_flag {
        log.push(*result);
    }
    true
}

pub trait ClockView {
    fn check_a(&self, arg: i32) -> bool; // vtable slot at +0x22c
    fn check_b(&self) -> bool; // vtable slot at +0x100
    fn time_value(&self) -> Option<f32>; // None: time object pointer null
}

// 0x00512c90
pub fn elapsed_since(actor: Option<&dyn ClockView>, clock_now: u32, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some(a) = actor {
        if a.check_a(0) && a.check_b() {
            if let Some(t) = a.time_value() {
                if t > 0.0f32 {
                    *result = (clock_now as f32 - t) as f64;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    struct F { valid: bool, base: Option<u32>, contains: bool }
    impl FormView for F {
        fn valid(&self) -> bool { self.valid }
        fn process_object_base(&self) -> Option<u32> { self.base }
        fn list_contains(&self, _b: u32) -> bool { self.contains }
    }
    #[test]
    fn t14740() {
        let mut r = 9.0; let mut log = Vec::new();
        let f = F { valid: true, base: Some(7), contains: false };
        assert!(is_base_form_match(Some(&f), Some((0x27, 7)), false, &mut log, &mut r)); assert_eq!(r, 1.0);
        assert!(is_base_form_match(Some(&f), Some((0x27, 8)), false, &mut log, &mut r)); assert_eq!(r, 0.0);
        let f2 = F { valid: true, base: Some(7), contains: true };
        assert!(is_base_form_match(Some(&f2), Some((0x55, 99)), false, &mut log, &mut r)); assert_eq!(r, 1.0);
        let f3 = F { valid: false, base: Some(7), contains: true };
        assert!(is_base_form_match(Some(&f3), Some((0x27, 7)), false, &mut log, &mut r)); assert_eq!(r, 0.0);
        assert!(is_base_form_match(Some(&f2), None, false, &mut log, &mut r)); assert_eq!(r, 0.0);
    }
    struct C { a: bool, b: bool, t: Option<f32> }
    impl ClockView for C {
        fn check_a(&self, _x: i32) -> bool { self.a }
        fn check_b(&self) -> bool { self.b }
        fn time_value(&self) -> Option<f32> { self.t }
    }
    #[test]
    fn t12c90() {
        let mut r = 9.0;
        let c = C { a: true, b: true, t: Some(30.5) };
        assert!(elapsed_since(Some(&c), 100, &mut r)); assert_eq!(r, 69.5);
        let c = C { a: true, b: true, t: Some(0.0) };
        assert!(elapsed_since(Some(&c), 100, &mut r)); assert_eq!(r, 0.0);
        let c = C { a: true, b: false, t: Some(30.5) };
        assert!(elapsed_since(Some(&c), 100, &mut r)); assert_eq!(r, 0.0);
        let c = C { a: true, b: true, t: None };
        assert!(elapsed_since(Some(&c), 100, &mut r)); assert_eq!(r, 0.0);
    }
}
