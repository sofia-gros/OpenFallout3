//! Type-list removal and the remaining destructor body.

#[derive(Default)]
pub struct TypeLists { pub dummy: i32 }

/// Remove an entry's value from the type lists, in body order:
/// recognised forms (seam predicate) leave the all-list and, for
/// types 40/41, their per-type list; type 27 leaves the actors list,
/// types 42/43 the type-42 list; the player form (seam equality) and
/// type 81 leave the special list; type 28 with a present sub-object
/// (seam) leaves the type-28 list. Each list's own removal checks
/// membership first (seam-internal), decrements and restamps.
pub fn remove_by_type<FE: FnMut(&str)>(_lists: &mut TypeLists, kind: u32,
    recognised: bool, is_player: bool, has_sub: bool, mut ev: FE) {
    if recognised {
        ev("all");
        let target = match kind { 40 => Some("type40"), 41 => Some("type41"), _ => None };
        if let Some(t) = target {
            ev(t);
        }
    }
    if kind == 27 {
        ev("actors");
    } else if kind == 42 || kind == 43 {
        ev("type42");
    }
    if is_player {
        ev("special");
    }
    if kind == 81 {
        ev("special");
    } else if kind == 28 && has_sub {
        ev("type28");
    }
}

/// Destructor body: install the tag, run the base destructor step,
/// then release the owned member through the seam.
pub fn dtor_release<FE: FnMut(&str)>(tag: i32, mut ev: FE) -> i32 {
    ev(&format!("tag:{tag}"));
    ev("base");
    ev("release_member");
    tag
}
