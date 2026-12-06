// ---- Resource creation (0x00609220) ----
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Resource {
    pub f_c24: i32,
    pub f_c28: i32,
    pub f_c34: bool,
}
pub struct ResourceOwner {
    pub handle: Option<Resource>,
    pub register_a_ok: bool,
    pub register_b_ok: bool,
    pub fresh: Resource,
    pub events: Vec<String>,
}
impl ResourceOwner {
    pub fn create(&mut self) -> bool {
        self.events.push("heap_context:45".into());
        let mut resource = self.fresh;
        self.events.push("new_resource".into());
        self.handle = Some(resource);
        self.events.push("register_a".into());
        if !self.register_a_ok {
            return false;
        }
        self.events.push("register_b".into());
        if !self.register_b_ok {
            return false;
        }
        resource.f_c24 = 0;
        resource.f_c28 = 0;
        resource.f_c34 = false;
        self.handle = Some(resource);
        true
    }
}

// ---- Path manager tick (0x00608760) ----
#[derive(Clone, Copy)]
pub struct TaskData {
    pub queued: bool,
    pub process_amount: i32,
    pub check_ok: bool,
}
#[derive(Clone, Copy)]
pub struct Message {
    pub msg_type: i32,
    pub request_id: i32,
}
pub struct PathManager {
    pub state: i32,
    pub state_count: i32,
    pub timer_check_ok: bool,
    pub tasks: Vec<TaskData>,
    pub messages: Vec<Message>,
    pub detach_nodes: Vec<i32>,
    pub attach_nodes: Vec<i32>,
    /// Seam for the global world check, consumed once per call in order.
    pub world_checks: std::collections::VecDeque<bool>,
    pub events: Vec<String>,
}
impl PathManager {
    fn world_check(&mut self) -> bool {
        self.events.push("world_check".into());
        self.world_checks.pop_front().unwrap_or(false)
    }
    pub fn tick(&mut self) {
        self.events.push("enter_lock".into());
        match self.state {
            1 => {
                self.events.push("timer_check".into());
                if self.timer_check_ok {
                    self.state = 2;
                } else {
                    self.state_count += 1;
                }
            }
            3 => {
                self.events.push("timer_reset".into());
                self.state = 0;
                self.state_count = 0;
            }
            _ => {}
        }
        let mut count: i32 = 0;
        let tasks = std::mem::take(&mut self.tasks);
        for mut data in tasks {
            // Canon re-queries the map iterator each pass; exhausted list
            // ends the loop, modelled by the finite task list.
            if data.queued {
                self.events.push("process".into());
                count += data.process_amount;
                if (count as u32) > 10 {
                    break;
                }
                self.events.push("data_check".into());
                if data.check_ok {
                    data.queued = false; // canon SetQueued(false) on the task data
                    let _ = data.queued;
                    self.events.push("submit_tasklet".into());
                }
            }
        }
        let messages = std::mem::take(&mut self.messages);
        for msg in messages {
            match msg.msg_type {
                0 | 1 => {
                    self.events.push(format!("map_remove:{}", msg.request_id));
                    self.events.push("delete_message".into());
                }
                _ => {}
            }
        }
        let mut updated = false;
        let detach = std::mem::take(&mut self.detach_nodes);
        for node in detach {
            if self.world_check() {
                self.events.push(format!("alt_detach:{node}"));
            } else {
                self.events.push(format!("main_detach:{node}"));
            }
            updated = true;
        }
        let attach = std::mem::take(&mut self.attach_nodes);
        for node in attach {
            if self.world_check() {
                self.events.push(format!("alt_attach:{node}"));
            } else {
                self.events.push(format!("main_attach:{node}"));
            }
            updated = true;
        }
        if updated {
            if self.world_check() {
                self.events.push("alt_update_graph".into());
            } else {
                self.events.push("main_update".into());
            }
        }
        self.events.push("leave_lock".into());
    }
}
