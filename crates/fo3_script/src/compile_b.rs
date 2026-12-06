// Parameter encode. Canon address in comments: 0x0051af10.
// Count write + completion check implemented; per-type encode cases seam-held (MAPPING).

pub struct EncodeParam {
    pub name: String,
    pub ty: u32,
}
pub struct EncodeLine {
    pub output: Vec<u8>,
    pub output_offset: usize, // canon m_uiValueAfterSecondBuffer
    pub elapsed: u32,         // canon uiElapsedMilliseconds field (reused as consumed count)
    pub size: u32,            // canon uiSize
}
pub struct EncodeCompiler {
    pub errors: Vec<String>,
}

// 0x0051af10 (partial: see MAPPING)
pub fn encode_parameters(
    count: u16,
    params: &[EncodeParam],
    line: &mut EncodeLine,
    compiler: &mut EncodeCompiler,
    encode_one: &mut dyn FnMut(usize, &EncodeParam, &mut EncodeLine, &mut EncodeCompiler) -> Option<bool>,
) -> bool {
    line.elapsed = 0;
    let bytes = count.to_le_bytes();
    if line.output.len() < line.output_offset + 2 {
        line.output.resize(line.output_offset + 2, 0);
    }
    line.output[line.output_offset] = bytes[0];
    line.output[line.output_offset + 1] = bytes[1];
    line.output_offset += 2;
    let mut index: i16 = 0;
    while index < count as i16 {
        let i = index as usize;
        match encode_one(i, &params[i], line, compiler) {
            Some(true) => {}
            Some(false) => return false,
            None => return false, // canon default: return false
        }
        index += 1;
    }
    if line.elapsed < line.size {
        // canon error message text lives at 0x00dd4944 (not in body) -> seam placeholder recorded
        let name = if count > 0 { params[(count - 1) as usize].name.clone() } else { String::new() };
        compiler.errors.push(format!("encode incomplete: {name}"));
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t() {
        let params = vec![
            EncodeParam { name: "a".into(), ty: 1 },
            EncodeParam { name: "b".into(), ty: 1 },
        ];
        let mut line = EncodeLine { output: vec![0; 8], output_offset: 0, elapsed: 99, size: 0 };
        let mut comp = EncodeCompiler { errors: vec![] };
        let ok = encode_parameters(2, &params, &mut line, &mut comp, &mut |_, _, _, _| Some(true));
        assert!(ok);
        assert_eq!(&line.output[0..2], &[2u8, 0]);
        assert_eq!(line.output_offset, 2);
        // incomplete: elapsed < size
        let mut line = EncodeLine { output: vec![0; 8], output_offset: 0, elapsed: 0, size: 5 };
        let mut comp = EncodeCompiler { errors: vec![] };
        let ok = encode_parameters(1, &params, &mut line, &mut comp, &mut |_, _, l, _| {
            l.elapsed = 3;
            Some(true)
        });
        assert!(!ok);
        assert_eq!(comp.errors.len(), 1);
    }
}
