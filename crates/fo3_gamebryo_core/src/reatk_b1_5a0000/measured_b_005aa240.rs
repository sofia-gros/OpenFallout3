// ---- 0x005aa240: resolve a topic reference --------------------------------
// Trace: write the reference id through the id seam using the owner's file
// handle (index -1), look the form up by id, dynamic-cast it; on cast
// failure with a nonzero id, report with the global format string seam,
// the id, the owner name and the owner id (in that argument order).
pub trait TopicRefSeams {
    fn write_id_through_file(&mut self, id: &mut u32, file: usize);
    fn file_of_owner(&mut self, owner: usize) -> usize;
    fn form_by_id(&mut self, id: u32) -> usize;
    fn dynamic_cast_topic(&mut self, form: usize) -> usize;
    fn owner_name(&mut self, owner: usize) -> u32;
    fn report_bad_ref(&mut self, id: u32, name: u32, owner_id: u32);
}

pub fn resolve_topic_reference<S: TopicRefSeams>(
    reference: &mut usize,
    owner: usize,
    owner_id: u32,
    seams: &mut S,
) {
    let mut reference_id = *reference as u32;
    let file = seams.file_of_owner(owner);
    seams.write_id_through_file(&mut reference_id, file);
    let form = seams.form_by_id(reference_id);
    *reference = seams.dynamic_cast_topic(form);
    if *reference == 0 && reference_id != 0 {
        let name = seams.owner_name(owner);
        seams.report_bad_ref(reference_id, name, owner_id);
    }
}

