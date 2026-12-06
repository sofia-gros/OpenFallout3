//! Small state-machine drafts: shared-state advance (canon 0x00607520),
//! owner refresh/notify (canon 0x00609370), resource creation (canon
//! 0x00609220), and the path-manager tick (canon 0x00608760).

// ---- Shared state advance (0x00607520) ----
pub struct SharedState {
    pub state: u32,
    pub events: Vec<String>,
}
impl SharedState {
    pub fn advance(&mut self) {
        self.events.push("enter_lock".into());
        match self.state {
            1 => self.state = 0,
            2 => self.state = 3,
            _ => {}
        }
        self.events.push("leave_lock".into());
    }
}

// ---- Owner refresh/notify (0x00609370) ----
pub struct Owner {
    pub flag04: bool,
    pub key18: i32,
    pub slot_item: Option<i32>,
    pub listener_present: bool,
    pub flag64: bool,
    // Seam inputs.
    pub check_ok: bool,
    pub validate_result: bool,
    pub lock_acquired: bool,
    pub manager_flag_c34: bool,
    pub next_item: i32,
    pub events: Vec<String>,
}
impl Owner {
    fn dispatch(&mut self, ty: i32) {
        self.events.push(format!("dispatch:{ty}"));
    }
    pub fn refresh(&mut self) {
        self.events.push("guard:45".into()); // tag 0x2d = 45
        self.events.push("holder".into());
        if self.lock_acquired {
            self.events.push("lock_try:ok".into());
            if !self.check_ok {
                self.events.push("check:false".into());
                self.flag04 = true;
            } else {
                self.events.push("check:true".into());
                self.slot_item = Some(self.next_item);
                self.events.push("slot_set".into());
                self.events.push("validate".into());
                if !self.flag64 {
                    if self.validate_result {
                        if self.flag04 {
                            self.flag04 = false;
                        }
                        self.events.push("send:0".into());
                        self.dispatch(0);
                    } else {
                        self.events.push("send:1".into());
                        self.dispatch(1);
                    }
                }
            }
            self.events.push("lock_release".into());
        } else if self.manager_flag_c34 {
            self.events.push("lock_try:fail".into());
            self.events.push("send:1".into());
            self.dispatch(1); // notify(1)
        } else {
            self.events.push("lock_try:fail".into());
            self.flag04 = true;
        }
        self.events.push("holder".into());
        let _ = self.listener_present;
    }
}

