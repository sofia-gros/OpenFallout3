//! 0x004f8e60: rebuild a reference's model. Form type 0x2a (NPC) uses the
//! biped replace path; 0x2b (creature) loads each skin file in the list,
//! cloning it onto the skeleton; anything else defers to the base form.
//! Note: the canon builds the skin path by writing after the last
//! backslash of the model path; a model path with no backslash makes the
//! canon dereference a null-derived pointer (undefined behaviour, out of
//! scope) — this draft then falls back to the item name alone.

pub struct FileEntry {
    pub empty: bool,
    pub item: String,
}

pub struct Skin {
    pub loaded: bool,
    pub morpher: bool,
    pub skinned: bool,
    pub skeleton: bool,
    pub parent: bool,
}

pub struct ModelState {
    pub form_type: u8,
    pub has_biped: bool,
    pub has_anim: bool,
    pub has_3d: bool,
    pub is_actor: bool,
    pub files: Vec<FileEntry>,
    pub model_path: Option<String>,
    pub skins: Vec<Skin>,
    pub base_replace: bool,
    pub events: Vec<&'static str>,
    pub built_paths: Vec<String>,
}

pub fn replace_model(s: &mut ModelState) -> bool {
    let mut breturn = false;
    if s.has_anim {
        s.events.push("reset_transforms");
    }
    match s.form_type {
        0x2a => {
            if s.has_biped {
                s.events.push("npc_replace");
            }
            breturn = true;
        }
        0x2b => {
            if s.has_3d {
                if s.is_actor {
                    s.events.push("current_package");
                }
                s.events.push("prepare_worn");
                let mut idx = 0usize;
                while idx < s.files.len() && !s.files[idx].empty {
                    let base = s.model_path.clone().unwrap_or_default();
                    let path = match base.rfind('\\') {
                        Some(p) => format!("{}{}", &base[..=p], s.files[idx].item),
                        None => s.files[idx].item.clone(),
                    };
                    s.built_paths.push(path);
                    let skin = &s.skins[idx];
                    if skin.loaded {
                        if skin.morpher {
                            s.events.push("deep_copy");
                        } else {
                            s.events.push("clone");
                        }
                        if skin.skinned && skin.skeleton {
                            if skin.parent {
                                s.events.push("attach_child_parent");
                            } else {
                                s.events.push("attach_child_skel_parent");
                            }
                            s.events.push("attach_to_skeleton");
                        } else {
                            s.events.push("attach_node");
                        }
                    }
                    idx += 1;
                }
            }
            breturn = true;
        }
        _ => {}
    }
    if !breturn {
        s.events.push("base_replace");
        breturn = s.base_replace;
    }
    breturn
}
