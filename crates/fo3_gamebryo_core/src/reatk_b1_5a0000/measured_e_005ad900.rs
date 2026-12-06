// ---- 0x005ad900: resolve a stored reference by type ---------------------------
// Trace: write the id through the owner's file handle (index -1); type 0
// resolves with a dynamic cast, type 1 without; on failure, one of six
// report variants fires depending on file presence and the file's flag
// (format strings are canon string-table entries, kept inside the seam;
// the variant index preserves which string canon selects).
pub trait ResolveRefSeams {
    fn write_id_through_file(&mut self, id: &mut u32, file: usize);
    fn owner_file(&mut self, owner: usize) -> usize;
    fn form_by_id(&mut self, id: u32) -> usize;
    fn dynamic_cast_form(&mut self, form: usize) -> usize;
    fn file_flag(&mut self, file: usize) -> bool;
    fn file_vf_name(&mut self, file: usize) -> u32;
    fn file_name(&mut self, file: usize) -> u32;
    fn report(&mut self, variant: u32, id: u32, name: u32);
}

// variant numbering: type0: file+flag=0, file+name=1, nofile=2; type1: 3,4,5
// 0x005ad900
pub fn resolve_stored_reference<S: ResolveRefSeams>(
    stored_id: u32,
    ref_type: i32,
    owner: usize,
    seams: &mut S,
) -> usize {
    let mut form_id = stored_id;
    let file = seams.owner_file(owner);
    seams.write_id_through_file(&mut form_id, file);
    let mut form = 0usize;
    match ref_type {
        0 => {
            let raw = seams.form_by_id(form_id);
            form = seams.dynamic_cast_form(raw);
            if form == 0 {
                if file != 0 {
                    if seams.file_flag(file) {
                        let n = seams.file_vf_name(file);
                        seams.report(0, form_id, n);
                    } else {
                        let n = seams.file_name(file);
                        seams.report(1, form_id, n);
                    }
                } else {
                    seams.report(2, form_id, 0);
                }
            }
        }
        1 => {
            form = seams.form_by_id(form_id);
            if form == 0 {
                if file != 0 {
                    if seams.file_flag(file) {
                        let n = seams.file_vf_name(file);
                        seams.report(3, form_id, n);
                    } else {
                        let n = seams.file_name(file);
                        seams.report(4, form_id, n);
                    }
                } else {
                    seams.report(5, form_id, 0);
                }
            }
        }
        _ => {}
    }
    form
}

