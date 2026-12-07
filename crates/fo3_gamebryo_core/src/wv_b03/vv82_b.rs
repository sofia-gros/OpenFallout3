//! VV-82 batch B: SpeedTree SPT chunk parsers, UV projection, leaf
//! allocation, spline sampling and wind-curve accumulation.
//! Reader operations and cross-object calls are seams; the token
//! dispatch, arithmetic and store order follow the canon bodies.

/// Reader seam surface used by the SPT parsers.
pub trait SptReader {
    fn read_int(&mut self) -> i32;
    fn read_float(&mut self) -> f32;
    fn read_bool(&mut self) -> bool;
    fn read_string(&mut self) -> String;
    fn read_vec3(&mut self) -> [f32; 3];
    fn peek_int(&mut self) -> i32;
    fn position(&self) -> usize;
    fn total_size(&self) -> usize;
}

/// Owner state for the top-level SPT parse: the two floats that may be
/// copied to the second pair, plus seam-receiving members.
pub struct SpeedTreeInfoState {
    pub value18: f32,
    pub value1c: f32,
    pub value4c: f32,
    pub value50: f32,
}

/// Top-level SPT parse: the first token must be 1000 and the format
/// string must equal the expected-format seam string; then a token
/// loop (1002 header block, 1004 leaf block, 1011 wind block, anything
/// else malformed) runs until token 1001; a trailing 7000 chunk is
/// consumed when bytes remain and it peeks as 7000; finally the name
/// fix-up seam and the list self-fix seam run, and when value18 > -1.0
/// the pair (value18, value1c) is copied to (value4c, value50).
/// Returns true on success; errors panic with the canon messages.
#[allow(clippy::too_many_arguments)]
pub fn parse_speed_tree_file(
    state: &mut SpeedTreeInfoState,
    reader: &mut dyn SptReader,
    expected_format: &str,
    header_block: &mut dyn FnMut(&mut dyn SptReader),
    leaf_block: &mut dyn FnMut(&mut dyn SptReader),
    wind_block: &mut dyn FnMut(&mut dyn SptReader),
    trailing_block: &mut dyn FnMut(&mut dyn SptReader),
    name_fixup: &mut dyn FnMut(),
    list_fixup: &mut dyn FnMut(),
) -> bool {
    if reader.read_int() != 1000 {
        panic!("missing begin_file token");
    }
    let text = reader.read_string();
    if text != expected_format {
        panic!("not a valid SpeedTree SPT file");
    }
    let mut token = reader.read_int();
    loop {
        match token {
            1002 => header_block(reader),
            1004 => leaf_block(reader),
            1011 => wind_block(reader),
            _ => panic!("malformed SpeedTree SPT file"),
        }
        token = reader.read_int();
        if token == 1001 {
            break;
        }
    }
    if reader.position() < reader.total_size() && reader.peek_int() == 7000 {
        reader.read_int();
        trailing_block(reader);
    }
    name_fixup();
    list_fixup();
    if state.value18 > -1.0 {
        state.value4c = state.value18;
        state.value50 = state.value1c;
    }
    true
}

/// UV projection: for each vertex, the closest point on the segment
/// (center - axis*scale, center + axis*scale) is computed through the
/// segment-projection seam for both axes; u is the fast approximate
/// square root (bit hack, see fast_sqrt) of the squared distance from
/// the low end, divided by (2.0 * scale) in f64, cast to f32; a present range remaps u with
/// base + (range_lo - base) * u (and v with the second pair). The
/// mesh flag word is cleared before the loop and each UV pair is
/// appended through the seam.
pub struct UvProjector {
    pub axis0: [f32; 3],
    pub axis1: [f32; 3],
}

/// Fast approximate square root: the f32 bit pattern is halved as an
/// integer and biased by 0x1fc00000, then reinterpreted as f32. This
/// is deliberately NOT the exact square root; values differ by a few
/// percent.
pub fn fast_sqrt(f: f32) -> f32 {
    let bits = ((f.to_bits() as i32) >> 1) + 0x1fc00000;
    f32::from_bits(bits as u32)
}

pub fn project_uvs(
    projector: &UvProjector,
    center: [f32; 3],
    scale: f32,
    range: Option<[f32; 4]>,
    vertex_count: u16,
    vertex: &mut dyn FnMut(u16) -> [f32; 3],
    project: &mut dyn FnMut([f32; 3], [f32; 3], [f32; 3]) -> [f32; 3],
    clear_flag: &mut dyn FnMut(),
    append_uv: &mut dyn FnMut(f32, f32),
) {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let scaled = |a: [f32; 3], s: f32| [a[0] * s, a[1] * s, a[2] * s];
    let add = |a: [f32; 3], b: [f32; 3]| [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
    let lo0 = sub(center, scaled(projector.axis0, scale));
    let hi0 = add(center, scaled(projector.axis0, scale));
    let lo1 = sub(center, scaled(projector.axis1, scale));
    let hi1 = add(center, scaled(projector.axis1, scale));
    clear_flag();
    for i in 0..vertex_count {
        let point = vertex(i);
        let out0 = project(lo0, hi0, point);
        let d0 = sub(out0, lo0);
        let sq0 = d0[0] * d0[0] + d0[1] * d0[1] + d0[2] * d0[2];
        let mut u = (fast_sqrt(sq0) as f64 / (2.0 * scale as f64)) as f32;
        if let Some(r) = range {
            let base = r[2];
            u = base + (r[0] - base) * u;
        }
        let out1 = project(lo1, hi1, point);
        let d1 = sub(out1, lo1);
        let sq1 = d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2];
        let mut v = (fast_sqrt(sq1) as f64 / (2.0 * scale as f64)) as f32;
        if let Some(r) = range {
            let base = r[3];
            v = base + (r[1] - base) * v;
        }
        append_uv(u, v);
    }
}

/// Frond parse: token loop ending at 0x4651; 0x4652/53/54 read the
/// three control points, 0x4655 reads a string and stores its narrowed
/// form through the seam; anything else is a malformed error carrying
/// the token.
pub struct FrondInfo {
    pub p0: [f32; 3],
    pub p1: [f32; 3],
    pub p2: [f32; 3],
    pub name: String,
}

pub fn parse_frond(
    frond: &mut FrondInfo,
    next_element: &mut dyn FnMut() -> i32,
    read_vec3: &mut dyn FnMut() -> [f32; 3],
    read_text: &mut dyn FnMut() -> String,
    narrow: &mut dyn FnMut(String) -> String,
) {
    let mut token = next_element();
    loop {
        match token {
            0x4652 => frond.p0 = read_vec3(),
            0x4653 => frond.p1 = read_vec3(),
            0x4654 => frond.p2 = read_vec3(),
            0x4655 => {
                let text = read_text();
                frond.name = narrow(text);
            }
            _ => panic!("malformed frond info (token {})", token),
        }
        token = next_element();
        if token == 0x4651 {
            break;
        }
    }
}

/// Leaf allocation: the element count is stored; slot ids are filled
/// with random values in [0.0, 10000.0) through the range seam; the
/// vertex block holds size*16 floats whose first size*2 groups of 8
/// are (0,1,1,1, 1,0,0,0); each of rows tables holds
/// size*2*item_count*16 zero floats.
pub struct LeafBuffers {
    pub element_count: i32,
    pub slot_ids: Vec<f32>,
    pub verts: Vec<f32>,
    pub tables: Vec<Vec<f32>>,
}

pub fn allocate_leaf_buffers(
    size: i32,
    item_count: usize,
    rows: usize,
    random_range: &mut dyn FnMut(f32, f32) -> f32,
) -> LeafBuffers {
    let mut slot_ids = Vec::with_capacity(item_count);
    for _ in 0..item_count {
        slot_ids.push(random_range(0.0, 10000.0));
    }
    let mut verts = vec![0.0f32; (size * 16) as usize];
    let pattern = [0.0f32, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    for i in 0..(size * 2) as usize {
        verts[i * 8..i * 8 + 8].copy_from_slice(&pattern);
    }
    let table_count = (size * 2) as usize * item_count * 16;
    let tables = (0..rows).map(|_| vec![0.0f32; table_count]).collect();
    LeafBuffers {
        element_count: size,
        slot_ids,
        verts,
        tables,
    }
}

/// One leaf record as parsed by the general leaf block.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct LeafRecord {
    pub enabled: bool,
    pub color: [f32; 3],
    pub dimming: f32,
    pub name: String,
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub extent: [f32; 3],
}

/// General leaf state outside the per-leaf records.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct LeafGeneral {
    pub dimming: f32,
    pub kind: i32,
    pub spacing: f32,
    pub enabled: bool,
    pub scale: f32,
    pub angle: f32,
    pub method: i32,
}

/// General leaf parse: token loop ending at 1005. Token 1009 reads a
/// discarded int and a count, clears and resizes the record list
/// through the seams, then per record reads a discarded int and a
/// sub-token loop ending at 1008 (4000 bool, 4001 colour, 4002 float,
/// 4003 string passed through the cleanup seam, 4004/4005/4006 vec3,
/// 4007 discarded float, else malformed), applies the record through
/// the seam, and reads one more discarded int after the loop. Other
/// top tokens: 3000 dimming float, 3001 type int, 3002 spacing float,
/// 3003 discarded bool, 3004/3005 discarded float, 3009 enabled bool,
/// 3010 scale float, 3006 discarded bool, 3007 angle float, 3008
/// method int; anything else is malformed.
#[allow(clippy::too_many_arguments)]
pub fn parse_leaf_general(
    general: &mut LeafGeneral,
    reader: &mut dyn SptReader,
    clear_records: &mut dyn FnMut(),
    resize_records: &mut dyn FnMut(usize),
    clean_name: &mut dyn FnMut(String) -> String,
    apply_record: &mut dyn FnMut(usize, &LeafRecord),
) {
    let mut token = reader.read_int();
    loop {
        match token {
            1009 => {
                reader.read_int();
                let count = reader.read_int();
                clear_records();
                resize_records(count as usize);
                for i in 0..count as usize {
                    let mut record = LeafRecord::default();
                    reader.read_int();
                    let mut sub = reader.read_int();
                    loop {
                        match sub {
                            4000 => record.enabled = reader.read_bool(),
                            4001 => record.color = reader.read_vec3(),
                            4002 => record.dimming = reader.read_float(),
                            4003 => {
                                let raw = reader.read_string();
                                record.name = clean_name(raw);
                            }
                            4004 => record.origin = reader.read_vec3(),
                            4005 => record.direction = reader.read_vec3(),
                            4006 => record.extent = reader.read_vec3(),
                            4007 => {
                                reader.read_float();
                            }
                            _ => panic!("malformed single leaf information"),
                        }
                        sub = reader.read_int();
                        if sub == 1008 {
                            break;
                        }
                    }
                    apply_record(i, &record);
                }
                reader.read_int();
            }
            3000 => general.dimming = reader.read_float(),
            3001 => general.kind = reader.read_int(),
            3002 => general.spacing = reader.read_float(),
            3003 => {
                reader.read_bool();
            }
            3004 | 3005 => {
                reader.read_float();
            }
            3009 => general.enabled = reader.read_bool(),
            3010 => general.scale = reader.read_float(),
            3006 => {
                reader.read_bool();
            }
            3007 => general.angle = reader.read_float(),
            3008 => general.method = reader.read_int(),
            _ => panic!("malformed general leaf information"),
        }
        token = reader.read_int();
        if token == 1005 {
            break;
        }
    }
}

/// Branch data parse: a fresh branch-defaults object (produced by the
/// seam, which runs its construction) is filled from a token loop
/// ending at 1017; the first token must be 1016. Tokens 6000..6007 and
/// 6017 read a sub-object value through the seam into the matching
/// slot (6000 slot50-as-value, 6001 slot54, 6002 slot58, 6003 slot5c,
/// 6017 slot70, 6004 slot60, 6005 slot64, 6006 slot68, 6007 slot6c);
/// 6008/6009 read ints into the two counts; 6010..6014 read floats;
/// 6015/6016 read bools into the first two flags; anything else is
/// malformed.
pub struct BranchParseValues {
    pub slot50: usize,
    pub slot54: usize,
    pub slot58: usize,
    pub slot5c: usize,
    pub slot60: usize,
    pub slot64: usize,
    pub slot68: usize,
    pub slot6c: usize,
    pub slot70: usize,
}

pub fn parse_branch_data(
    defaults: &mut crate::wv_b03::vv82_a::BranchDefaults,
    values: &mut BranchParseValues,
    reader: &mut dyn SptReader,
    read_sub_value: &mut dyn FnMut() -> usize,
) {
    if reader.read_int() != 1016 {
        panic!("malformed branch data");
    }
    let mut token = reader.read_int();
    loop {
        match token {
            6000 => values.slot50 = read_sub_value(),
            6001 => values.slot54 = read_sub_value(),
            6002 => values.slot58 = read_sub_value(),
            6003 => values.slot5c = read_sub_value(),
            6017 => values.slot70 = read_sub_value(),
            6004 => values.slot60 = read_sub_value(),
            6005 => values.slot64 = read_sub_value(),
            6006 => values.slot68 = read_sub_value(),
            6007 => values.slot6c = read_sub_value(),
            6008 => defaults.count_a = reader.read_int(),
            6009 => defaults.count_b = reader.read_int(),
            6010 => defaults.factor_a = reader.read_float(),
            6011 => defaults.factor_b = reader.read_float(),
            6012 => defaults.factor_c = reader.read_float(),
            6013 => defaults.factor_d = reader.read_float(),
            6014 => defaults.factor_e = reader.read_float(),
            6015 => defaults.flag_a = reader.read_bool() as u8,
            6016 => defaults.flag_b = reader.read_bool() as u8,
            _ => panic!("malformed general branch information"),
        }
        token = reader.read_int();
        if token == 1017 {
            break;
        }
    }
}

/// Vector normalisation in the canon form: the reciprocal of the
/// f32 square root of the squared length is computed once and each
/// component is multiplied by it (not divided by the length; the
/// rounding differs).
pub fn normalize_vec3(a: [f32; 3]) -> [f32; 3] {
    let mag = 1.0f32 / (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] * mag, a[1] * mag, a[2] * mag]
}

/// Leaf lighting: two normalised direction vectors (position minus
/// centre, light minus centre) are dotted; the angle term is
/// cos(dot) in f32; the blend factor is
/// scalar + (1.0 - scalar) * ((angle + 1.0) * 0.5); the colour seam
/// receives the current colour scaled by that factor, with flag true.
pub fn leaf_lighting(
    position: [f32; 3],
    tree_center: [f32; 3],
    light_pos: [f32; 3],
    light_scalar: f32,
    colour: [f32; 3],
    apply_colour: &mut dyn FnMut([f32; 3], bool),
) {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = normalize_vec3;
    let v1 = norm(sub(position, tree_center));
    let v2 = norm(sub(light_pos, tree_center));
    let dot = v1[0] * v2[0] + v1[1] * v2[1] + v1[2] * v2[2];
    let angle = dot.cos();
    let factor = light_scalar + (1.0 - light_scalar) * ((angle + 1.0) * 0.5);
    apply_colour(
        [colour[0] * factor, colour[1] * factor, colour[2] * factor],
        true,
    );
}

/// Wind segment accumulation: two curves are built from the pairs
/// through the seams and the second is normalised; when curves exist,
/// the last curve is evaluated through its norm at the last weight
/// and appended to the combined list, as is the first curve evaluated
/// at the second curve's value at w; then the first curve is appended
/// to curves and combined, the second to norms, and w to weights.
#[allow(clippy::too_many_arguments)]
pub fn add_wind_segment(
    curves_empty: bool,
    last_index: usize,
    make_curve: &mut dyn FnMut(f32, f32) -> usize,
    normalise: &mut dyn FnMut(usize),
    eval_last: &mut dyn FnMut() -> usize,
    eval_first_at_second: &mut dyn FnMut(usize) -> usize,
    append: &mut dyn FnMut(&str, usize),
    append_weight: &mut dyn FnMut(f32),
    a: [f32; 2],
    b: [f32; 2],
    w: f32,
) {
    let p0 = make_curve(a[0], a[1]);
    let p1 = make_curve(b[0], b[1]);
    normalise(p1);
    if !curves_empty {
        let _ = last_index;
        let combined_value = eval_last();
        append("combined", combined_value);
        let v = eval_first_at_second(p1);
        append("combined", v);
    }
    append("curves", p0);
    append("combined", p0);
    append("norms", p1);
    append_weight(w);
}

/// Spline resampling: a fresh curve is built by evaluating the spline
/// seam at i/count for i in 0..count; samples are cleared and resized;
/// sample 0 is the first control point; for each interior j the
/// segment containing j/count is found by scanning from the previous
/// segment, and the sample is (a, lerp of the segment's y values at
/// the local fraction, 0, 0, 0); the last sample is the last control
/// point.
pub fn resample_spline(
    count: usize,
    control_points: &[[f32; 5]],
    evaluate: &mut dyn FnMut(f32) -> [f32; 5],
) -> Vec<[f32; 5]> {
    let mut curve = Vec::with_capacity(count);
    for i in 0..count {
        curve.push(evaluate(i as f32 / count as f32));
    }
    let mut samples = vec![[0.0f32; 5]; count];
    let mut z = 0usize;
    samples[z] = control_points[z];
    for j in 1..count - 1 {
        let mut a = j as f32 / count as f32;
        for k in z..count - 1 {
            if a >= curve[k][0] && a < curve[k + 1][0] {
                z = k;
                break;
            }
        }
        let mut point = [a, 0.0, 0.0, 0.0, 0.0];
        a = (a - curve[z][0]) / (curve[z + 1][0] - curve[z][0]);
        point[1] = curve[z][1] + (curve[z + 1][1] - curve[z][1]) * a;
        samples[j] = point;
    }
    samples[count - 1] = control_points[control_points.len() - 1];
    samples
}

/// Greedy node matching: a used array starts all false; for each node
/// i, later nodes j are scanned while the used slot at the running
/// index (starting at i+1, incrementing per j) is false; the closest
/// unused node strictly inside the limit and strictly below the best
/// distance so far (initially f32::MAX) becomes the partner; a found
/// partner marks its used slot and the pair is recorded.
pub struct MatchPair {
    pub first: usize,
    pub second: usize,
}

pub fn match_nodes(
    positions: &[[f32; 3]],
    limit: f32,
    approx_distance: &mut dyn FnMut([f32; 3], [f32; 3]) -> f32,
) -> Vec<MatchPair> {
    let n = positions.len();
    let mut used = vec![false; n];
    let mut pairs = Vec::new();
    for i in 0..n {
        let mut second: Option<usize> = None;
        let mut best = f32::MAX;
        let mut best_index = usize::MAX;
        let mut index = i + 1;
        let mut j = i + 1;
        while j < n && !used[index] {
            if !used[index] {
                let distance = approx_distance(positions[i], positions[j]);
                if distance < limit && distance < best {
                    best = distance;
                    second = Some(j);
                    best_index = index;
                }
            }
            index += 1;
            j += 1;
        }
        if let Some(partner) = second {
            used[best_index] = true;
            pairs.push(MatchPair {
                first: i,
                second: partner,
            });
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct ScriptReader {
        ints: VecDeque<i32>,
        floats: VecDeque<f32>,
        bools: VecDeque<bool>,
        strings: VecDeque<String>,
        vec3s: VecDeque<[f32; 3]>,
        pos: usize,
        size: usize,
        peek: i32,
    }
    impl ScriptReader {
        fn new() -> Self {
            ScriptReader {
                ints: VecDeque::new(),
                floats: VecDeque::new(),
                bools: VecDeque::new(),
                strings: VecDeque::new(),
                vec3s: VecDeque::new(),
                pos: 0,
                size: 0,
                peek: 0,
            }
        }
    }
    impl SptReader for ScriptReader {
        fn read_int(&mut self) -> i32 {
            self.ints.pop_front().unwrap()
        }
        fn read_float(&mut self) -> f32 {
            self.floats.pop_front().unwrap()
        }
        fn read_bool(&mut self) -> bool {
            self.bools.pop_front().unwrap()
        }
        fn read_string(&mut self) -> String {
            self.strings.pop_front().unwrap()
        }
        fn read_vec3(&mut self) -> [f32; 3] {
            self.vec3s.pop_front().unwrap()
        }
        fn peek_int(&mut self) -> i32 {
            self.peek
        }
        fn position(&self) -> usize {
            self.pos
        }
        fn total_size(&self) -> usize {
            self.size
        }
    }

    #[test]
    fn spt_parse_happy_and_copy() {
        let mut r = ScriptReader::new();
        r.ints = vec![1000, 1002, 1001].into();
        r.strings = vec!["SPT".to_string()].into();
        let mut st = SpeedTreeInfoState {
            value18: 2.0,
            value1c: 3.0,
            value4c: 0.0,
            value50: 0.0,
        };
        let calls = std::cell::RefCell::new(Vec::new());
        let ok = parse_speed_tree_file(
            &mut st,
            &mut r,
            "SPT",
            &mut |_| calls.borrow_mut().push("h"),
            &mut |_| calls.borrow_mut().push("l"),
            &mut |_| calls.borrow_mut().push("w"),
            &mut |_| calls.borrow_mut().push("t"),
            &mut || calls.borrow_mut().push("n"),
            &mut || calls.borrow_mut().push("f"),
        );
        assert!(ok);
        assert_eq!(*calls.borrow(), vec!["h", "n", "f"]);
        assert_eq!((st.value4c, st.value50), (2.0, 3.0));
    }

    #[test]
    #[should_panic(expected = "missing begin_file token")]
    fn spt_parse_bad_header() {
        let mut r = ScriptReader::new();
        r.ints = vec![999].into();
        let mut st = SpeedTreeInfoState {
            value18: -1.0,
            value1c: 0.0,
            value4c: 0.0,
            value50: 0.0,
        };
        let _ = parse_speed_tree_file(
            &mut st,
            &mut r,
            "SPT",
            &mut |_| {},
            &mut |_| {},
            &mut |_| {},
            &mut |_| {},
            &mut || {},
            &mut || {},
        );
    }

    #[test]
    fn uv_projection_midpoint() {
        let projector = UvProjector {
            axis0: [1.0, 0.0, 0.0],
            axis1: [0.0, 1.0, 0.0],
        };
        let mut out = Vec::new();
        project_uvs(
            &projector,
            [0.0, 0.0, 0.0],
            2.0,
            None,
            1,
            &mut |_| [0.0, 0.0, 0.0],
            &mut |lo, _hi, p| [p[0].clamp(lo[0], 2.0), p[1], p[2]],
            &mut || {},
            &mut |u, v| out.push((u, v)),
        );
        // closest point on axis0 segment to origin is origin; distance to lo0 (-2,0,0) is 2; u = 2/(2*2)=0.5
        assert_eq!(out[0].0, 0.5);
    }

    #[test]
    fn normalize_uses_reciprocal_multiply() {
        // For this vector, component-wise division by the length and
        // multiplication by its reciprocal round differently in f32
        // (verified by an independent f32 computation).
        let v = normalize_vec3([-7.312715, 6.948675, 5.275492]);
        assert_eq!(v[1], 0.6104008);
        assert_eq!(v[2], 0.4634214);
    }

    #[test]
    fn fast_sqrt_is_bit_hack_not_exact() {
        // bits of 2.0f32: 0x40000000 >> 1 = 0x20000000; + 0x1fc00000
        // = 0x3fc00000, which is exactly 1.5f32 (exact sqrt is ~1.4142).
        assert_eq!(fast_sqrt(2.0), 1.5);
        assert_eq!(fast_sqrt(4.0), 2.0);
        assert_ne!(fast_sqrt(2.0), 2.0f32.sqrt());
    }

    #[test]
    fn frond_and_leaf_alloc() {
        let mut frond = FrondInfo {
            p0: [0.0; 3],
            p1: [0.0; 3],
            p2: [0.0; 3],
            name: String::new(),
        };
        let mut tokens = vec![0x4652, 0x4655, 0x4651].into_iter();
        parse_frond(
            &mut frond,
            &mut || tokens.next().unwrap(),
            &mut || [1.0, 2.0, 3.0],
            &mut || "wide".to_string(),
            &mut |s| s.to_uppercase(),
        );
        assert_eq!(frond.p0, [1.0, 2.0, 3.0]);
        assert_eq!(frond.name, "WIDE");
        let buffers = allocate_leaf_buffers(2, 3, 2, &mut |lo, hi| {
            assert_eq!((lo, hi), (0.0, 10000.0));
            7.0
        });
        assert_eq!(buffers.slot_ids, vec![7.0; 3]);
        assert_eq!(buffers.verts.len(), 32);
        assert_eq!(&buffers.verts[0..8], &[0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0]);
        assert_eq!(buffers.tables[0].len(), 2 * 2 * 3 * 16);
    }

    #[test]
    fn leaf_general_parse() {
        let mut r = ScriptReader::new();
        r.ints = vec![3001, 42, 1005].into();
        let mut g = LeafGeneral::default();
        parse_leaf_general(
            &mut g,
            &mut r,
            &mut || {},
            &mut |_| {},
            &mut |s| s,
            &mut |_, _| {},
        );
        assert_eq!(g.kind, 42);
    }

    #[test]
    fn branch_parse_and_lighting_and_spline_and_match() {
        let mut r = ScriptReader::new();
        r.ints = vec![1016, 6008, 11, 1017].into();
        let mut d = crate::wv_b03::vv82_a::new_branch_defaults(&mut || 0);
        let mut values = BranchParseValues {
            slot50: 0,
            slot54: 0,
            slot58: 0,
            slot5c: 0,
            slot60: 0,
            slot64: 0,
            slot68: 0,
            slot6c: 0,
            slot70: 0,
        };
        parse_branch_data(&mut d, &mut values, &mut r, &mut || 5);
        assert_eq!(d.count_a, 11);
        let mut applied = Vec::new();
        leaf_lighting(
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            0.0,
            [2.0, 2.0, 2.0],
            &mut |c, f| applied.push((c, f)),
        );
        // dot=1, cos(1)=0.5403, factor=(0.5403+1)*0.5=0.77015; colour=2*factor
        assert!((applied[0].0[0] - 1.5403).abs() < 0.001);
        let samples = resample_spline(
            3,
            &[[0.0, 0.0, 0.0, 0.0, 0.0], [1.0, 10.0, 0.0, 0.0, 0.0]],
            &mut |t| [t, t * 10.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(samples[0], [0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(samples[2], [1.0, 10.0, 0.0, 0.0, 0.0]);
        let pairs = match_nodes(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [5.0, 0.0, 0.0]],
            2.0,
            &mut |a, b| (a[0] - b[0]).abs(),
        );
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0].first, pairs[0].second), (0, 1));
    }
}
