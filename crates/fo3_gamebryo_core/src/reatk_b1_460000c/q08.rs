//! q08: split from p08 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x004647c0: owner idle assignment ----

/// TLS tag context (same model as m07).
pub struct TlsCtx {
    /// Current tag.
    pub current: i32,
    /// Recorded set/restore values.
    pub log: Vec<i32>,
}

impl TlsCtx {
    /// New context.
    pub fn new() -> Self {
        Self { current: 0, log: Vec::new() }
    }
    /// Guard entry.
    pub fn set(&mut self, tag: i32) -> i32 {
        let saved = self.current;
        self.current = tag;
        self.log.push(tag);
        saved
    }
    /// Guard exit.
    pub fn restore(&mut self, saved: i32) {
        self.current = saved;
        self.log.push(saved);
    }
}

/// Idle object: ref count and user count.
pub struct IdleRef {
    /// Reference count.
    pub refs: i32,
    /// User count at +0x10.
    pub users: i32,
}

/// Scene: ref count plus delete flag.
pub struct SceneC {
    /// Identity token.
    pub id: usize,
    /// Reference count.
    pub refs: i32,
    /// Whether the delete seam fired.
    pub deleted: bool,
}

/// Animation stub.
pub struct AnimC {
    /// First check seam result.
    pub check_a: bool,
    /// Second check seam result.
    pub check_b: bool,
    /// Recorded stop seam calls: (free queued, force delete).
    pub stop_log: Vec<(bool, bool)>,
}

/// Actor stub.
#[derive(Clone)]
pub struct ActorC {
    /// Animation from the get-anim seam.
    pub anim: Option<Rc<RefCell<AnimC>>>,
    /// Palette value read through the anim data chain.
    pub palette_value: u32,
    /// Flag at +0x142.
    pub flag_142: bool,
    /// Recorded notify seam calls: (type, value).
    pub notify_log: Vec<(i32, u32)>,
}

/// Form stub.
pub struct FormC {
    /// Identity token.
    pub id: usize,
    /// Model token (the +0x18 member address in canon).
    pub model_token: usize,
}

/// Idle owner.
pub struct IdleOwner {
    /// Current idle (+0x10).
    pub current_idle: Option<Rc<RefCell<IdleRef>>>,
    /// State field at +0x08.
    pub field_08: i32,
    /// Mode field at +0x0c.
    pub mode: i32,
    /// Forms.
    pub forms: [Option<FormC>; 2],
    /// Scenes.
    pub scenes: [Option<Rc<RefCell<SceneC>>>; 2],
    /// Direct anim at +0x30.
    pub anim_direct: Option<Rc<RefCell<AnimC>>>,
    /// Actor at +0x34.
    pub actor: Option<ActorC>,
    /// Value field at +0x18.
    pub field_18: u32,
    /// Whether the owner deleted itself.
    pub destroyed: bool,
    /// TLS context (guard tag 0x33).
    pub tls: TlsCtx,
}

impl IdleOwner {
    /// Empty owner.
    pub fn new() -> Self {
        Self {
            current_idle: None,
            field_08: 0,
            mode: 0,
            forms: [None, None],
            scenes: [None, None],
            anim_direct: None,
            actor: None,
            field_18: 0,
            destroyed: false,
            tls: TlsCtx::new(),
        }
    }

    fn resolve_anim(&self) -> Option<Rc<RefCell<AnimC>>> {
        match &self.anim_direct {
            Some(a) => Some(a.clone()),
            None => self.actor.as_ref().and_then(|a| a.anim.clone()),
        }
    }

    /// 0x004647c0: under the tag guard (0x33): replace the idle when
    /// different (old ref decremented without a delete check, new ref
    /// incremented). With an idle: for each form with an actor, build
    /// its sequence (seam 0x00471ef0; smart-pointer assignment releases
    /// the old scene and retains the new), apply the palette value
    /// (seam), and set the actor flag; increment the idle user count;
    /// state = 1. Modes 2/3 with an actor resolve the anim (direct, else
    /// the actor's; missing anim deletes the owner and returns): check
    /// A true notifies (0xd, field_18) in mode 3 only; check A false
    /// stops the anim (true, false) via the 0x00460090 seam. Mode 0 with
    /// an actor resolves the anim the same way and returns early when
    /// check B holds. Without an idle: state = 0.
    pub fn set_idle(
        &mut self,
        idle: Option<Rc<RefCell<IdleRef>>>,
        build: &mut dyn FnMut(usize, usize) -> Option<Rc<RefCell<SceneC>>>,
        apply_palette: &mut dyn FnMut(usize, u32),
    ) {
        let saved = self.tls.set(0x33);
        let same = match (&self.current_idle, &idle) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if !same {
            if let Some(old) = &self.current_idle {
                old.borrow_mut().refs -= 1;
            }
            self.current_idle = idle.clone();
            if let Some(new) = &idle {
                new.borrow_mut().refs += 1;
            }
        }
        if let Some(idle_rc) = &idle {
            for i in 0..2 {
                if let (Some(form), Some(actor)) = (&self.forms[i], &mut self.actor) {
                    let built = build(form.id, form.model_token);
                    if let Some(old) = &self.scenes[i] {
                        let mut o = old.borrow_mut();
                        o.refs -= 1;
                        if o.refs == 0 {
                            o.deleted = true;
                        }
                    }
                    if let Some(new) = &built {
                        new.borrow_mut().refs += 1;
                    }
                    self.scenes[i] = built;
                    let scene_id = self.scenes[i].as_ref().map(|s| s.borrow().id).unwrap_or(0);
                    let palette = actor.palette_value;
                    apply_palette(scene_id, palette);
                    actor.flag_142 = true;
                }
            }
            idle_rc.borrow_mut().users += 1;
            self.field_08 = 1;
            if self.actor.is_some() && (self.mode == 2 || self.mode == 3) {
                let anim = self.resolve_anim();
                match anim {
                    None => {
                        self.destroyed = true;
                        self.tls.restore(saved);
                        return;
                    }
                    Some(anim) => {
                        if anim.borrow().check_a {
                            if self.mode == 3 {
                                let v = self.field_18;
                                self.actor.as_mut().unwrap().notify_log.push((0xd, v));
                            }
                        } else {
                            anim.borrow_mut().stop_log.push((true, false));
                        }
                    }
                }
            } else if self.actor.is_some() && self.mode == 0 {
                let anim = self.resolve_anim();
                match anim {
                    None => {
                        self.destroyed = true;
                        self.tls.restore(saved);
                        return;
                    }
                    Some(anim) => {
                        if anim.borrow().check_b {
                            self.tls.restore(saved);
                            return;
                        }
                    }
                }
            }
        } else {
            self.field_08 = 0;
        }
        self.tls.restore(saved);
    }
}

impl Default for IdleOwner {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00479c00: octahedron shape construction ----

/// Built shape record (the geometry constructor seam arguments plus
/// the property/post seam effects).
pub struct ShapeData {
    /// Vertex count (6).
    pub vertex_count: u16,
    /// Vertices.
    pub vertices: Vec<[f32; 3]>,
    /// Normals pointer token (null in canon).
    pub normals: Option<usize>,
    /// Colors (6 copies of the input color).
    pub colors: Vec<[f32; 4]>,
    /// Texture pointer token (null in canon).
    pub textures: Option<usize>,
    /// Texture sets (0).
    pub texture_sets: i32,
    /// Data flags (0).
    pub data_flags: i32,
    /// Triangle count (8).
    pub triangle_count: u16,
    /// Triangle indices (24).
    pub triangles: Vec<u16>,
    /// Whether the property block was attached.
    pub property: bool,
    /// Recorded post seam calls: (a, b).
    pub post_log: Vec<(i32, i32)>,
}

/// 0x00479c00: build the 6-vertex octahedron: vertex 0 at
/// (0, 0, radius * 1.4142135), the equatorial square at ±radius, and
/// vertex 5 at (0, 0, -radius * 1.4142135); six copies of the color;
/// the fixed 24-index triangle list; construct the shape (seam
/// arguments recorded). With `add_property`, attach a fresh property
/// block (seam, recorded) and run the post seam with (0, 0).
pub fn make_octahedron(radius: f32, color: [f32; 4], add_property: bool) -> ShapeData {
    let neg = -radius;
    let vertices = vec![
        [0.0, 0.0, radius * 1.4142135],
        [neg, radius, 0.0],
        [radius, radius, 0.0],
        [radius, neg, 0.0],
        [neg, neg, 0.0],
        [0.0, 0.0, neg * 1.4142135],
    ];
    let colors = vec![color; 6];
    let triangles: Vec<u16> = vec![
        0, 2, 1, 0, 3, 2, 0, 4, 3, 0, 1, 4, 1, 2, 5, 2, 3, 5, 3, 4, 5, 4, 1, 5,
    ];
    let mut shape = ShapeData {
        vertex_count: 6,
        vertices,
        normals: None,
        colors,
        textures: None,
        texture_sets: 0,
        data_flags: 0,
        triangle_count: 8,
        triangles,
        property: false,
        post_log: Vec::new(),
    };
    if add_property {
        shape.property = true;
        shape.post_log.push((0, 0));
    }
    shape
}
