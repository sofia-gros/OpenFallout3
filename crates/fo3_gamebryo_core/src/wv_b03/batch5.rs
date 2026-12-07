//! Fifth batch: the wildcard matcher and its character helpers, path
//! component normalisation, identity matrices, curve/spline evaluation,
//! the Bezier interpolation, a tree rotation, and a copy wrapper.

use crate::wv_b03::small_b::convert_char;

fn byte_at(bytes: &[u8], i: usize) -> u8 {
    *bytes.get(i).unwrap_or(&0)
}

fn to_upper(value: i32) -> i32 {
    (value as u8).to_ascii_uppercase() as i32
}

/// Recursive wildcard match (glob with ?, *, [...] classes and
/// backslash escapes). The shared flag word selects case handling in
/// the character conversion: bit 0 set means identity, clear means
/// upper-case folding. Return values are the original's: 0 no match,
/// 1 match, 2 for a trailing-star partial result, or a deeper result
/// propagated unchanged.
pub fn wild_match(string: &[u8], pattern: &[u8], shared_flag: u32) -> i32 {
    wild_match_at(string, 0, pattern, 0, shared_flag)
}

fn wild_match_at(string: &[u8], s: usize, pattern: &[u8], p: usize, shared_flag: u32) -> i32 {
    let mut p = p;
    let c3 = byte_at(pattern, p);
    p += 1;
    if c3 == 0 {
        return (byte_at(string, s) == 0) as i32;
    }
    if c3 == b'?' {
        return wild_match_at(string, s + 1, pattern, p, shared_flag);
    }
    if c3 == b'*' {
        if byte_at(pattern, p) == 0 {
            return 1;
        }
        let mut s = s;
        while byte_at(string, s) != 0 {
            let result = wild_match_at(string, s, pattern, p, shared_flag);
            if result != 0 {
                return result;
            }
            s += 1;
        }
        return 2;
    }
    if c3 == b'[' {
        if byte_at(string, s) == 0 {
            return 0;
        }
        let invert = byte_at(pattern, p) == b'^';
        if invert {
            p += 1;
        }
        // Find the closing bracket, honouring backslash escapes.
        let mut end = p;
        let mut escaped = false;
        while byte_at(pattern, end) != 0 {
            if escaped {
                escaped = false;
            } else if byte_at(pattern, end) == b'\\' {
                escaped = true;
            } else if byte_at(pattern, end) == b']' {
                break;
            }
            end += 1;
        }
        if byte_at(pattern, end) != b']' {
            return 0;
        }
        let mut range_low: u8 = 0;
        let mut escaped = byte_at(pattern, p) == b'-';
        let mut p = p;
        while p < end {
            if !escaped && byte_at(pattern, p) == b'\\' {
                escaped = true;
            } else if !escaped && byte_at(pattern, p) == b'-' {
                range_low = byte_at(pattern, p - 1);
            } else {
                let sc = byte_at(string, s);
                let folded = if (shared_flag & 1) != 0 {
                    sc
                } else {
                    sc.to_ascii_uppercase()
                };
                if byte_at(pattern, p + 1) != b'-' {
                    if range_low == 0 {
                        range_low = byte_at(pattern, p);
                    }
                    let mut c = range_low;
                    while c <= byte_at(pattern, p) {
                        let folded_c = if (shared_flag & 1) != 0 {
                            c
                        } else {
                            c.to_ascii_uppercase()
                        };
                        if folded_c == folded {
                            return if invert {
                                0
                            } else {
                                wild_match_at(string, s + 1, pattern, end + 1, shared_flag)
                            };
                        }
                        c = c.wrapping_add(1);
                        if c == 0 {
                            break;
                        }
                    }
                }
                range_low = 0;
                escaped = false;
            }
            p += 1;
        }
        return if invert {
            wild_match_at(string, s + 1, pattern, end + 1, shared_flag)
        } else {
            0
        };
    }
    let mut c3 = c3;
    if c3 == b'\\' {
        c3 = byte_at(pattern, p);
        p += 1;
        if c3 == 0 {
            return 0;
        }
    }
    let left = convert_char(c3 as i8, shared_flag, &mut to_upper) as u8;
    let right = convert_char(byte_at(string, s) as i8, shared_flag, &mut to_upper) as u8;
    if left == right {
        wild_match_at(string, s + 1, pattern, p, shared_flag)
    } else {
        0
    }
}

/// Path component normalisation driven by the shared flag word:
/// bit 3 skips leading spaces; bits 1-2 select split/rebuild through
/// the seams, keeping the drive/directory only when bit 1 is set and
/// the extension only when bit 2 is set; otherwise a plain copy.
pub struct PathParts {
    pub drive: String,
    pub directory: String,
    pub filename: String,
    pub extension: String,
}

pub fn normalise_path_components(
    source: &str,
    shared_flag: u32,
    split: &mut dyn FnMut(&str) -> PathParts,
    make: &mut dyn FnMut(&str, &str, &str, &str) -> String,
    copy: &mut dyn FnMut(&str) -> String,
) -> String {
    let mut source = source;
    if (shared_flag & 8) != 0 {
        while source.starts_with(' ') {
            source = &source[1..];
        }
    }
    if (shared_flag & 6) != 0 {
        let mut parts = split(source);
        if (shared_flag & 2) == 0 {
            parts.drive.clear();
            parts.directory.clear();
        }
        if (shared_flag & 4) == 0 {
            parts.extension.clear();
        }
        make(&parts.drive, &parts.directory, &parts.filename, &parts.extension)
    } else {
        copy(source)
    }
}

/// Strip-and-copy: a leading drive prefix (length > 3 and ':' at
/// index 1) and a leading "data\" prefix are skipped, then the
/// remainder is copied through the seam; its result is returned.
pub fn strip_and_copy_path(
    path: &str,
    size: u32,
    copy: &mut dyn FnMut(&str, u32) -> i32,
) -> i32 {
    let mut rest = path;
    if path.len() > 3 && path.as_bytes()[1] == b':' {
        rest = &path[3..];
    }
    if rest.len() >= 5 && rest[..5].eq_ignore_ascii_case("data\\") {
        rest = &rest[5..];
    }
    copy(rest, size)
}

/// Sets the 4x4 matrix to identity, element by element in row order.
pub fn set_identity_matrix(m: &mut [[f32; 4]; 4]) {
    m[0][0] = 1.0;
    m[0][1] = 0.0;
    m[0][2] = 0.0;
    m[0][3] = 0.0;
    m[1][0] = 0.0;
    m[1][1] = 1.0;
    m[1][2] = 0.0;
    m[1][3] = 0.0;
    m[2][0] = 0.0;
    m[2][1] = 0.0;
    m[2][2] = 1.0;
    m[2][3] = 0.0;
    m[3][0] = 0.0;
    m[3][1] = 0.0;
    m[3][2] = 0.0;
    m[3][3] = 1.0;
}

/// Identity-matrix construction that also returns the matrix.
pub fn identity_matrix() -> [[f32; 4]; 4] {
    let mut m = [[0.0; 4]; 4];
    set_identity_matrix(&mut m);
    m
}

/// Sample-curve evaluation: only a full 500-sample table evaluates.
/// The index truncates 499*t; the last sample is taken directly,
/// otherwise the two neighbours are interpolated with the step
/// constant in double precision; the result is rescaled into
/// [low, high] and jittered by the range seam over [-noise, noise].
#[derive(Clone, Copy)]
pub struct CurveSample {
    pub x: f32,
    pub y: f32,
    pub rest: [f32; 4],
}

pub struct Curve {
    pub low: f32,
    pub high: f32,
    pub noise: f32,
    pub samples: Vec<CurveSample>,
}

const CURVE_STEP: f64 = 0.0020040080416947603;

pub fn evaluate_curve(curve: &Curve, t: f32, range: &mut dyn FnMut(f32, f32) -> f32) -> f32 {
    let mut result = 0.0f32;
    if curve.samples.len() == 500 {
        let index = (499.0f64 * t as f64) as i32;
        if index == 499 {
            result = curve.samples[index as usize].y;
        } else {
            let fraction =
                ((t as f64 - index as f64 * CURVE_STEP) / CURVE_STEP) as f32;
            let next = curve.samples[index as usize + 1].y;
            let value = curve.samples[index as usize].y;
            result = (next - value) * fraction + value;
        }
        result = (curve.high - curve.low) * result + curve.low;
        result += range(-curve.noise, curve.noise);
    }
    result
}

/// Cubic Bezier through de Casteljau lerps on 2D points.
pub fn bezier2(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    fn lerp(from: f32, to: f32, t: f32) -> f32 {
        from + (to - from) * t
    }
    fn lerp2(from: (f32, f32), to: (f32, f32), t: f32) -> (f32, f32) {
        (lerp(from.0, to.0, t), lerp(from.1, to.1, t))
    }
    let a = lerp2(p0, p1, t);
    let b = lerp2(p1, p2, t);
    let c = lerp2(p2, p3, t);
    let d = lerp2(a, b, t);
    let e = lerp2(b, c, t);
    (lerp(d.0, e.0, t), lerp(d.1, e.1, t))
}

/// Spline evaluation over six-float points: with more than one point,
/// t is clamped to [0, 1], scaled by count-1, and the containing
/// segment is interpolated through the seam with the four control
/// points 3k..3k+3; the final point is returned for the last segment.
/// With at most one point the freshly made point (dimension seam)
/// is returned unchanged.
pub fn evaluate_spline(
    points: &[[f32; 6]],
    t: f32,
    make_point: &mut dyn FnMut(i32) -> [f32; 6],
    control: &mut dyn FnMut(i32) -> [f32; 6],
    interpolate: &mut dyn FnMut([f32; 6], [f32; 6], [f32; 6], [f32; 6], f32) -> [f32; 6],
) -> [f32; 6] {
    let mut result = make_point(2);
    let count = points.len() as i32;
    if count > 1 {
        let mut t = t.max(0.0);
        t = (count - 1) as f32 * t.min(1.0);
        let frac = t - (t as i32) as f32;
        let mut done = false;
        for k in 0..count {
            if done {
                break;
            }
            if k == count - 1 {
                result = points[k as usize];
                done = true;
            } else if (k as f32) <= t && t < (k + 1) as f32 {
                result = interpolate(
                    control(3 * k),
                    control(3 * k + 1),
                    control(3 * k + 2),
                    control(3 * k + 3),
                    frac,
                );
                done = true;
            }
        }
    }
    result
}

/// Tree rotation (left rotation around the node's left child in the
/// original's field naming): nodes live in an arena; f0/f4/f8 are
/// left/parent/right indices, `nil` marks the sentinel whose isnil
/// byte is set.
#[derive(Clone)]
pub struct TreeNode {
    pub left: usize,
    pub parent: usize,
    pub right: usize,
    pub key: String,
    pub value: f32,
    pub color: u8,
    pub isnil: u8,
}

pub fn rotate_tree_node(nodes: &mut [TreeNode], head: usize, node: usize) {
    let old = nodes[node].left;
    nodes[node].left = nodes[old].right;
    if nodes[nodes[old].right].isnil == 0 {
        let right = nodes[old].right;
        nodes[right].parent = node;
    }
    nodes[old].parent = nodes[node].parent;
    if node == nodes[head].parent {
        nodes[head].parent = old;
    } else if node == nodes[nodes[node].parent].right {
        let parent = nodes[node].parent;
        nodes[parent].right = old;
    } else {
        let prev = nodes[node].parent;
        nodes[prev].left = old;
    }
    nodes[old].right = node;
    nodes[node].parent = old;
}

/// Backward-copy wrapper: the forward copy seam runs over the range
/// into the destination; the returned offset is dest - (last - first).
pub fn backward_copy_offset(
    source_len: usize,
    dest_index: usize,
    forward_copy: &mut dyn FnMut(),
) -> usize {
    let result = dest_index - source_len;
    forward_copy();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_index_uses_double_product() {
        // t chosen so the float product 499.0*t truncates to 289
        // while the canon double product truncates to 288. Sample
        // y equals its index, so the result range reveals the index.
        // Step-shaped samples expose the index: index 288 blends
        // 0 -> 1 (result = fraction < 1), index 289 sits on the
        // plateau (result = 1).
        let samples: Vec<CurveSample> = (0..500)
            .map(|i| CurveSample {
                x: 0.0,
                y: if i >= 289 { 1.0 } else { 0.0 },
                rest: [0.0; 4],
            })
            .collect();
        let curve = Curve { low: 0.0, high: 1.0, noise: 0.0, samples };
        let result = evaluate_curve(&curve, 0.5791583, &mut |_, _| 0.0);
        assert!(result < 1.0, "result={result}");
    }

    #[test]
    fn wild_match_basics() {
        assert_eq!(wild_match(b"abc", b"abc", 0), 1);
        assert_eq!(wild_match(b"abc", b"abd", 0), 0);
        assert_eq!(wild_match(b"abc", b"a?c", 0), 1);
        assert_eq!(wild_match(b"abc", b"a*", 0), 1);
        assert_eq!(wild_match(b"abc", b"*c", 0), 1);
        // The star branch falls through to its distinctive return 2
        // when no suffix position matches.
        assert_eq!(wild_match(b"abc", b"*d", 0), 2);
        assert_eq!(wild_match(b"Abc", b"a?c", 0), 1);
        assert_eq!(wild_match(b"Abc", b"a?c", 1), 0);
        assert_eq!(wild_match(b"b", b"[a-c]", 0), 1);
        assert_eq!(wild_match(b"z", b"[a-c]", 0), 0);
        assert_eq!(wild_match(b"z", b"[^a-c]", 0), 1);
    }

    #[test]
    fn identity_and_bezier() {
        let m = identity_matrix();
        assert_eq!(m[0][0], 1.0);
        assert_eq!(m[1][1], 1.0);
        assert_eq!(m[2][2], 1.0);
        assert_eq!(m[3][3], 1.0);
        assert_eq!(m[0][1], 0.0);
        let mid = bezier2((0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0), 0.5);
        assert!((mid.0 - 0.5).abs() < 1e-6);
        assert!((mid.1 - 0.75).abs() < 1e-6);
    }

    #[test]
    fn curve_eval() {
        let mut samples = Vec::new();
        for i in 0..500 {
            samples.push(CurveSample {
                x: i as f32,
                y: i as f32 / 500.0,
                rest: [0.0; 4],
            });
        }
        let curve = Curve {
            low: 10.0,
            high: 20.0,
            noise: 0.0,
            samples,
        };
        let v = evaluate_curve(&curve, 1.0, &mut |lo, hi| (lo + hi) / 2.0);
        // Last sample is 499/500, rescaled: 10 + 10 * 0.998 = 19.98.
        assert!((v - 19.98).abs() < 0.001);
        let empty = Curve {
            low: 0.0,
            high: 1.0,
            noise: 0.0,
            samples: Vec::new(),
        };
        assert_eq!(evaluate_curve(&empty, 0.5, &mut |_, _| 0.0), 0.0);
    }

    #[test]
    fn strip_copy() {
        let mut seen = String::new();
        let r = strip_and_copy_path("C:\\data\\file.txt", 260, &mut |rest, size| {
            seen = rest.to_string();
            size as i32
        });
        assert_eq!(seen, "file.txt");
        assert_eq!(r, 260);
    }
}
