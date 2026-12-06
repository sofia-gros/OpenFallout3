//! Scene-graph creation (canon at 0x0061fef0) and menu item action
//! (canon at 0x00618a90). All external objects are seams.

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frustum {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub near: f64,
    pub far: f64,
    pub orthographic: bool,
}

/// Interface manager state plus seam data for the scene-graph draft.
pub struct SceneMaker {
    pub depth: f32,
    pub aspect: f32,
    /// Renderer seam: (width, height) when group and buffer both exist.
    pub buffer_size: Option<(u32, u32)>,
    pub next_graph_id: i32,
    pub events: Vec<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Graph {
    pub id: i32,
    pub rotation: [[f32; 3]; 3],
    pub frustum: Option<Frustum>,
    pub camera_translate: Option<(f64, f64, f64)>,
}

impl SceneMaker {
    pub fn create_graph(
        &mut self,
        graph: Option<Graph>,
        name: &str,
        perspective: bool,
    ) -> Graph {
        self.events.push("memory_scope".into());
        let mut graph = match graph {
            Some(g) => g,
            None => {
                self.events.push(format!("create_graph:{name}"));
                Graph {
                    id: self.next_graph_id,
                    rotation: [[0.0; 3]; 3],
                    frustum: None,
                    camera_translate: None,
                }
            }
        };
        graph.rotation = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        self.events.push("set_rotation".into());
        // Width fetch, then a separate height fetch (canon re-queries group).
        let width = self.buffer_size.map(|s| s.0).unwrap_or(0);
        self.events.push("get_width".into());
        let height = self.buffer_size.map(|s| s.1).unwrap_or(0);
        self.events.push("get_height".into());
        self.aspect = ((width as f32 / height as f32) as f64 / (4.0f32 / 3.0f32) as f64) as f32;
        let frustum = Frustum {
            left: 0.0,
            right: self.aspect as f64 * 1280.0,
            top: 960.0,
            bottom: 0.0,
            near: 0.0,
            far: 10000.0,
            orthographic: true,
        };
        graph.camera_translate = Some((-frustum.right * 0.5, 0.0, -frustum.top * 0.5));
        graph.frustum = Some(frustum);
        self.events.push("set_frustum".into());
        self.events.push("set_translate".into());
        if !perspective {
            self.events.push(format!("init_scene:{}:true", self.depth));
            self.events.push("create_main_root".into());
            self.events.push("name:InterfaceManager: Main Root".into());
            self.events.push("attach_main".into());
            self.events.push(format!("main_translate:{}", self.depth));
            self.events.push("create_cursor_root".into());
            self.events.push("name:InterfaceManager: Cursor Root".into());
            self.events.push("attach_cursor".into());
            self.events.push(format!("cursor_translate:{}", self.depth));
            self.events.push(format!("init_scene:{}:false", self.depth));
            return graph;
        }
        self.events.push("setup_perspective:35".into());
        graph
    }
}

// ---- Menu item action (0x00618a90) ----

pub fn is_gun(t: u8) -> bool {
    (3..=12).contains(&t)
}
pub fn is_small(t: u8) -> bool {
    (3..=9).contains(&t)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Form {
    pub id: i32,
    pub type_id: u8,
    /// Byte at canon form offset 0xf4 (element size 1).
    pub byte_f4: u8,
}

#[derive(Clone, Copy)]
pub struct Entry {
    pub form: Form,
    pub extra_first: Option<i32>,
    pub check_zero: bool,
    pub ranged_count: i32,
}

/// Player/inventory seams with a call log in canon order.
pub struct MenuAction {
    pub flag24: bool,
    pub key28: i32,
    pub has_inventory: bool,
    pub entry: Option<Entry>,
    pub state_check_results: std::collections::VecDeque<i32>,
    pub lookup_form_zero: Form,
    pub counter_count: i32,
    pub counter_max: i32,
    pub message_text: String,
    pub events: Vec<String>,
}

impl MenuAction {
    fn state_check(&mut self) -> i32 {
        self.events.push("state_check".into());
        self.state_check_results.pop_front().unwrap_or(-1)
    }

    pub fn run(&mut self) {
        self.events.push("get_inventory".into());
        let entry = if self.has_inventory {
            self.events.push(format!("get_entry:{}", self.key28));
            self.entry
        } else {
            None
        };
        let ref_data = match entry {
            Some(e) => e.extra_first,
            None => None,
        };
        let ranged = match entry {
            Some(e) => {
                e.form.type_id == 0x28 && is_gun(e.form.byte_f4) && !is_small(e.form.byte_f4)
            }
            None => false,
        };
        if !self.flag24 || !self.has_inventory || entry.is_none() {
            return;
        }
        let entry = entry.unwrap();
        let form = entry.form;
        if self.state_check() != -1 && form.type_id == 0x18 {
            return;
        }
        if self.state_check() != -1 && form.type_id == 0x28 {
            return;
        }
        // Canon compares form pointers; identity is modelled by form id.
        if form.id == self.lookup_form_zero.id {
            self.events.push("counter_count:16".into());
            let n = self.counter_count;
            self.events.push("counter_max:16".into());
            if self.counter_max == n {
                self.events.push(format!("message:{}:2", self.message_text));
                return;
            }
        }
        let count = if ranged { entry.ranged_count } else { 1 };
        if !entry.check_zero {
            self.events.push(format!("add_a:{}:{}:{:?}", form.id, count, ref_data));
        } else {
            self.events.push(format!("add_b:{}:{}:{:?}", form.id, count, ref_data));
        }
        self.events.push("after".into());
        self.events.push("proc_update:1".into());
        self.events.push("refresh".into());
        self.events.push("entry_cleanup".into());
        self.events.push("pool_release".into());
    }
}
