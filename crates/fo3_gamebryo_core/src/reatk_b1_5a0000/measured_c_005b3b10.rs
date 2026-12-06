// ---- 0x005b3b10: recursive max span -------------------------------------------
// Trace: best starts at -1; walk the chain in order, d = f18 - f14, and
// best takes d whenever !(best > d); then for each non-null sub-object (in
// order) recurse and fold the same way.
pub struct SpanNode {
    pub chain: Vec<(f32, f32)>, // (f14, f18) in chain order
    pub subs: Vec<Option<SpanNode>>,
}

// 0x005b3b10
pub fn max_span(node: &SpanNode) -> f32 {
    let mut best = -1.0f32;
    for &(f14, f18) in &node.chain {
        let d = f18 - f14;
        if !(best > d) {
            best = d;
        }
    }
    for sub in &node.subs {
        if let Some(s) = sub {
            let v = max_span(s);
            if !(best > v) {
                best = v;
            }
        }
    }
    best
}

