// Parameter extraction. Canon address in comments: 0x00517950.
// Varargs modelled as output slots; type-info table (canon at 0x00f51360) is a seam.

#[derive(Clone, Copy)]
pub struct Param {
    pub ty: u32,
}
pub struct FormInfo {
    pub form_id: u32,
    pub form_type: u8,
    pub is_reference: bool,
    pub actor_like: bool, // seam callee at 0x00452690 result for this form type
}
pub struct Seams<'a> {
    pub is_reference_type: &'a dyn Fn(u32) -> bool, // type-info table lookup seam
    pub lookup_ref: &'a dyn Fn(i16) -> Option<FormInfo>,
    pub compiled: bool,
    /// seam for all branches not implemented in this draft (see MAPPING hold)
    pub extract_rest: &'a mut dyn FnMut(usize, u32) -> bool,
}

fn read_i16(data: &[u8], off: usize) -> i16 {
    i16::from_le_bytes([*data.get(off).unwrap_or(&0), *data.get(off + 1).unwrap_or(&0)])
}

// 0x00517950 (reference branches for types 3/50/53 implemented; rest seam-held)
pub fn extract_parameters(
    params: Option<&[Param]>,
    data: &[u8],
    offset: &mut usize,
    seams: &mut Seams,
    outputs: &mut [Option<u32>],
) -> bool {
    let Some(params) = params else { return false };
    let count = read_i16(data, *offset);
    *offset += 2;
    let mut index: i16 = 0;
    while index < count {
        let i = index as usize;
        let p = &params[i];
        if (seams.is_reference_type)(p.ty) {
            if *data.get(*offset).unwrap_or(&0) != b'r' {
                return false;
            }
            *offset += 1;
            let ref_index = read_i16(data, *offset);
            *offset += 2;
            let r = (seams.lookup_ref)(ref_index);
            if seams.compiled {
                if let Some(form) = r {
                    let mut valid = false;
                    match p.ty {
                        3 => {
                            if form.actor_like {
                                outputs[i] = if form.is_reference { Some(form.form_id) } else { None };
                                if outputs[i].is_some() {
                                    valid = true;
                                }
                            }
                        }
                        50 => {
                            if form.actor_like || form.form_type == 85 {
                                outputs[i] = Some(form.form_id);
                                valid = true;
                            }
                        }
                        53 => {
                            outputs[i] = if form.is_reference || form.form_type == 85 {
                                Some(form.form_id)
                            } else {
                                None
                            };
                            if outputs[i].is_some() {
                                valid = true;
                            }
                        }
                        _ => {
                            if !(seams.extract_rest)(i, p.ty) {
                                return false;
                            }
                            valid = true;
                        }
                    }
                    let _ = valid;
                }
            }
        } else if !(seams.extract_rest)(i, p.ty) {
            return false;
        }
        index += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(params: Option<&[Param]>, data: &[u8]) -> (bool, Vec<Option<u32>>) {
        let mut off = 0usize;
        let mut out = vec![None; 1];
        let mut seams = Seams {
            is_reference_type: &|_| true,
            lookup_ref: &|_| Some(FormInfo { form_id: 42, form_type: 0, is_reference: true, actor_like: true }),
            compiled: true,
            extract_rest: &mut |_, _| true,
        };
        let r = extract_parameters(params, data, &mut off, &mut seams, &mut out);
        (r, out)
    }
    #[test]
    fn t() {
        assert!(!run(None, &[]).0);
        // count=1, 'r', ref_index=0
        let (r, out) = run(Some(&[Param { ty: 3 }]), &[1, 0, b'r', 0, 0]);
        assert!(r);
        assert_eq!(out[0], Some(42));
        let (r, _) = run(Some(&[Param { ty: 3 }]), &[1, 0, b'x', 0, 0]);
        assert!(!r);
    }
}
