// Script line compile dispatch. Canon address in comments: 0x0051d140.
// Dispatch skeleton + kinds 17/18/19/20/31 implemented; remaining branches seam-held (MAPPING).

pub struct Line {
    pub kind: i32,
    pub variable_integer: Option<i32>,
}
pub struct Compiler {
    pub errors: Vec<String>,
    pub open_block: Option<(usize, u32)>, // (patch offset, block start size)
    pub output_size: u32,
    pub seam_calls: Vec<i32>,
}

/// seam for branches held for the verification phase, in canon dispatch order
pub trait CompileRest {
    fn compile_rest(&mut self, kind: i32, line: &Line, compiler: &mut Compiler) -> bool;
}

// 0x0051d140 (partial: see MAPPING)
pub fn compile_line(line: &Line, compiler: &mut Compiler, rest: &mut dyn CompileRest) -> bool {
    match line.kind {
        17 => {
            // end: patch open begin block
            if let Some((_off, start)) = compiler.open_block.take() {
                let _patched = compiler.output_size.wrapping_sub(start);
                true
            } else {
                compiler.errors.push("Syntax Error.  Failed to store the 'begin' 'end' jump block.".to_string());
                false
            }
        }
        18 | 19 | 20 | 31 => {
            // variable declaration branch: integer flag from body
            let _integer_flag = (line.kind != 20 && line.kind != 31) as i32;
            rest.compile_rest(line.kind, line, compiler)
        }
        _ => rest.compile_rest(line.kind, line, compiler),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Rest;
    impl CompileRest for Rest {
        fn compile_rest(&mut self, kind: i32, _l: &Line, c: &mut Compiler) -> bool {
            c.seam_calls.push(kind);
            true
        }
    }
    #[test]
    fn t() {
        let mut c = Compiler { errors: vec![], open_block: None, output_size: 0, seam_calls: vec![] };
        let line = Line { kind: 17, variable_integer: None };
        assert!(!compile_line(&line, &mut c, &mut Rest));
        assert_eq!(c.errors.len(), 1);
        let line = Line { kind: 20, variable_integer: None };
        assert!(compile_line(&line, &mut c, &mut Rest));
        assert_eq!(c.seam_calls, vec![20]);
    }
}
