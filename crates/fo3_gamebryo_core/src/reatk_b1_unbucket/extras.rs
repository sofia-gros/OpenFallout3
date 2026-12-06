// Extra-data index lookups. Hex addresses in comments are evidence anchors.
use std::collections::VecDeque;

pub struct Provider {
    pub responses: VecDeque<Option<i32>>,
    pub calls: u32,
}
impl Provider {
    pub fn next(&mut self) -> Option<i32> {
        self.calls += 1;
        self.responses.pop_front().unwrap_or(None)
    }
}
// 004e82b0: -1 default, else provider entry value.
pub fn extra_value_82b0(p: &mut Provider) -> i32 {
    let mut result = -1;
    if let Some(v) = p.next() {
        result = v;
    }
    result
}
// 004e8290: same shape, different entry field (modelled by provider value).
pub fn extra_value_8290(p: &mut Provider) -> i32 {
    let mut result = -1;
    if let Some(v) = p.next() {
        result = v;
    }
    result
}
// 004e8de0: provider is called in the condition and again in the body.
pub fn extra_value_8de0(p: &mut Provider) -> u32 {
    let mut result = 0u32;
    if p.next().is_some() {
        // Canon dereferences the second call's result; None here is canon UB, kept as 0.
        if let Some(v) = p.next() {
            result = v as u32;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prov(v: Vec<Option<i32>>) -> Provider {
        Provider { responses: v.into(), calls: 0 }
    }
    #[test]
    fn t82b0() {
        assert_eq!(extra_value_82b0(&mut prov(vec![None])), -1);
        assert_eq!(extra_value_82b0(&mut prov(vec![Some(42)])), 42);
    }
    #[test]
    fn t8290() {
        assert_eq!(extra_value_8290(&mut prov(vec![None])), -1);
        assert_eq!(extra_value_8290(&mut prov(vec![Some(-7)])), -7);
    }
    #[test]
    fn t8de0_call_count() {
        let mut p = prov(vec![None]);
        assert_eq!(extra_value_8de0(&mut p), 0);
        assert_eq!(p.calls, 1);
        let mut p = prov(vec![Some(1), Some(99)]);
        assert_eq!(extra_value_8de0(&mut p), 99);
        assert_eq!(p.calls, 2);
    }
}
