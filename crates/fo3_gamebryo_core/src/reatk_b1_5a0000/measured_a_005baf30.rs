// ---- 0x005baf30: set flag bit 5 with modified bookkeeping -----------------
pub trait FlagFormSeams {
    // Returns the file handle's check result; None when there is no file.
    fn file_at(&mut self, index: i32) -> Option<bool>;
    fn set_flag_value(&mut self, value: bool);
    fn set_modified(&mut self, modified: bool);
    fn notify_global(&mut self, payload: usize);
    fn payload_source(&mut self) -> usize;
    fn manager_notify(&mut self, id: u32);
}

pub struct FlagForm {
    pub flags: u32, // +0x08
    pub ref_id: u32, // +0x0C
}

impl FlagForm {
    pub fn is_flag5(&self) -> bool {
        ((self.flags >> 5) & 1) != 0
    }
    // 0x005baf30
    pub fn set_flag5<S: FlagFormSeams>(&self, value: bool, seams: &mut S) {
        if value != self.is_flag5() {
            let mut modified = true;
            let file_check = seams.file_at(0);
            if value && file_check != Some(true) {
                modified = false;
            }
            seams.set_flag_value(value);
            seams.set_modified(modified);
        }
        if value {
            let payload = seams.payload_source();
            seams.notify_global(payload);
            seams.manager_notify(self.ref_id);
        }
    }
}

