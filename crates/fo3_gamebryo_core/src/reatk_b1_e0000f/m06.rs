//! 0x004e3dc0: add a reference to its cell (choose its directory node).
//! Trace notes: flag-0x40 bases notify through the world object first.
//! Type 0x23 (water) in a waterless interior cell logs a warning and
//! returns early when the global setting byte is false. The directory
//! choice is one long if/else chain over sentinel base identities, then
//! predicate fallbacks; Named(n) is the canon's numbered node factory.
//! The G54/G58 portal construction sub-blocks run in chain order before
//! the directory is produced. After selection, type 0x23 also joins the
//! head list; the player takes a two-object attach sequence, everyone
//! else attaches through the loading-aware pair.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    None,
    Child0,
    Named(u32),
    B4,
    B8,
    Lookup,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BaseKind {
    Other,
    G4c,
    G54,
    G58,
    G50,
    G5c,
}

#[derive(Default, Clone, Copy)]
pub struct PortalState {
    pub g54_extra: bool,
    pub g54_bound: bool,
    pub g54_linked: bool,
    pub g58_extra: bool,
    pub g58_portal: bool,
    pub links: [bool; 2],
    pub link_dest: [bool; 2],
    pub g50_plane: bool,
    pub g50_prim: bool,
}

pub struct CellState {
    pub ref_present: bool,
    pub has_3d: bool,
    pub base_flag40: bool,
    pub has_cell_obj: bool,
    pub base_type: u8,
    pub world_toggle: bool,
    pub is_interior: bool,
    pub cell_flag2: bool,
    pub setting_false: bool,
    pub base_kind: BaseKind,
    pub is_v100: bool,
    pub flag4000: bool,
    pub check_24ee0: bool,
    pub prim: bool,
    pub v224: bool,
    pub base_d3260: bool,
    pub extra_flag_one: Option<bool>,
    pub geom_check: bool,
    pub setting: bool,
    pub linked_key: bool,
    pub cell_lookup: bool,
    pub ref_ec740: bool,
    pub is_player: bool,
    pub player_fade0: bool,
    pub loading: bool,
    pub node_present: bool,
    pub e6ad0: bool,
    pub check_61a040: bool,
    pub global_flag2: bool,
    pub unk_aa: i32,
    pub counts_match: bool,
    pub unk26: bool,
    pub portal: PortalState,
    pub events: Vec<&'static str>,
}

pub fn add_to_cell(s: &mut CellState) -> (Dir, bool) {
    let mut fade = false;
    if !s.ref_present || !s.has_3d {
        return (Dir::None, fade);
    }
    if s.base_flag40 && s.has_cell_obj {
        s.events.push("notify_obj");
    }
    if s.base_type == 0x23 {
        s.events.push("water_touch");
        if s.world_toggle {
            s.events.push("world_toggle_set");
        }
        if s.is_interior && !s.cell_flag2 {
            s.events.push("water_warn");
            if s.setting_false {
                return (Dir::None, fade);
            }
        }
    }
    let mut dir = Dir::None;
    if s.is_v100 {
        dir = Dir::Child0;
    } else if s.base_kind == BaseKind::G4c {
        dir = Dir::Named(1);
    } else if s.base_kind == BaseKind::G54 {
        if s.portal.g54_extra {
            if !s.portal.g54_bound && !s.portal.g54_linked {
                s.events.push("portal_create_bound");
            }
            s.events.push("portal_shape_vb8");
            s.events.push("portal_register");
        }
        dir = Dir::Named(1);
    } else if s.base_kind == BaseKind::G58 && !s.flag4000 {
        if !s.portal.g58_extra {
            if s.portal.g58_portal {
                s.events.push("portal_init");
                s.events.push("portal_shared_create");
                for i in 0..2 {
                    if s.portal.links[i] {
                        if s.portal.link_dest[i] {
                            s.events.push(if i == 0 { "portal_link0" } else { "portal_link1" });
                        }
                    } else {
                        s.events.push("portal_register_self");
                    }
                }
            }
        }
        dir = Dir::Named(6);
    } else if s.base_kind == BaseKind::G50 {
        dir = Dir::Named(5);
        if !s.portal.g50_plane {
            s.events.push("plane_create");
        }
        s.events.push("plane_set_angles");
        s.events.push("plane_set_pos");
        if s.portal.g50_prim {
            s.events.push("plane_set_size");
        }
    } else if s.base_kind == BaseKind::G5c {
        dir = Dir::Named(8);
    } else if s.check_24ee0 && s.base_type == 0x1e {
        dir = Dir::B4;
        if !s.base_d3260 {
            s.events.push("da620");
        }
    } else if s.check_24ee0 || s.prim {
        dir = if s.base_type == 0xe { Dir::B8 } else { Dir::Named(1) };
    } else if s.base_type == 0xd {
        dir = Dir::B8;
    } else {
        if s.base_type == 0x25 {
            s.events.push("da620");
        } else if s.v224 {
            dir = Dir::Named(4);
        } else if s.base_type == 0x1e && !s.base_d3260 {
            s.events.push("da620");
        } else if let Some(flag_one) = s.extra_flag_one {
            if flag_one && s.geom_check {
                fade = true;
                s.events.push("da620");
            }
        }
        if dir == Dir::None && s.setting && s.linked_key && s.cell_lookup {
            dir = Dir::Lookup;
        }
        if dir == Dir::None {
            dir = Dir::Named(3);
        }
    }
    if s.ref_ec740 {
        s.events.push("d4fe0");
    }
    if s.base_type == 0x23 {
        s.events.push("add_head");
        s.events.push("unk64_notify");
    }
    if dir != Dir::None {
        if s.is_player {
            s.events.push("player_attach0");
            s.events.push("player_refresh0");
            if s.player_fade0 {
                s.events.push("player_fade0");
            }
            s.events.push("player_attach1");
            s.events.push("player_refresh1");
        } else {
            if !s.loading {
                s.events.push("attach_ref_dir");
            } else {
                s.events.push("attach_ref_dir_loading");
            }
            if s.node_present {
                if s.base_flag40 {
                    s.events.push("node_flag8000");
                } else if s.e6ad0 {
                    s.events.push("node_unkc4_6");
                }
                if s.check_61a040 || s.global_flag2 {
                    s.events.push("node_fade");
                    s.events.push("node_set_fade_params");
                } else {
                    s.events.push("node_init");
                }
                if s.unk_aa > 0 && s.counts_match && s.unk26 {
                    s.events.push("d3ef0");
                }
            }
        }
    }
    (dir, fade)
}
