// ---- 0x005be260: ensure navmesh info registered ---------------------------
// Trace: look info up by form id; if no linked object, create info, attach
// this, store it as the linked object, run the second attach, register it
// with the manager and return true; otherwise attach this and return false.
pub trait NavInfoSeams {
    fn lookup_info(&mut self, form_id: u32) -> usize;
    fn linked_object(&mut self) -> usize;
    fn make_info(&mut self) -> usize;
    fn info_attach_a(&mut self, info: usize, mesh: usize);
    fn set_linked_object(&mut self, info: usize);
    fn info_attach_b(&mut self, info: usize, mesh: usize);
    fn manager_register(&mut self, info: usize);
}

// 0x005be260
pub fn ensure_navmesh_info<S: NavInfoSeams>(form_id: u32, mesh: usize, seams: &mut S) -> bool {
    let mut info = seams.lookup_info(form_id);
    if seams.linked_object() == 0 {
        info = seams.make_info();
        seams.info_attach_a(info, mesh);
        seams.set_linked_object(info);
        seams.info_attach_b(info, mesh);
        seams.manager_register(info);
        return true;
    }
    seams.info_attach_a(info, mesh);
    false
}

