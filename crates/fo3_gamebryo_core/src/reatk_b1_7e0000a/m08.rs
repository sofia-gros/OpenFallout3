//! Module m08: same-place interaction gate (007ef4a0).

pub struct F4a0Self {
    pub world: i32,
    pub cell: Option<u32>,       // flag-pointer identity seam
    pub cell_flagged: bool,      // cell present and flags24&1
    pub form_kind: Option<u8>,   // form type04 when the form seam exists
    pub is_special_form: bool,   // form identity in the two special globals
    pub is_actor_like: bool,     // v100()
    pub kind9: bool,             // v100() and v214()==9
    pub base_value: f64,         // value query seam result
    pub stored_index: i32,       // unk1c (-1 unset)
    pub has_text: bool,          // text object present and non-empty seam
    pub text_value: Option<f32>, // text float seam
    pub index08: i32,            // unk08
}
pub struct F4a0Other { pub present: bool, pub is_actor_like: bool, pub world: i32, pub cell: Option<u32>, pub cell_flagged: bool }

// ---- v007ef4a0: can the other actor use this handler's place? Null other
// -> false. Without a self form, an actor-like other delegates to its own
// handler seam. Same-place test: when the other's cell is unflagged, same
// requires self cell absent (after dropping unflagged self cell) and equal
// worlds; when flagged, pointer equality. When same and the value seam
// call succeeds: v==0 derives a value (special forms 20; kind9 90 with the
// no-clamp flag; other forms base + 0 for types 0x15/0x1b/0x20/0x21 else
// base + 20, clamped >= 0); a still-zero v becomes the fallback seam
// constant. On success with stored_index unset and a non-empty text seam,
// the index is recomputed from the text value and the lookup seam fires
// for index08 in [0,6). Returns the seam call result.
#[allow(clippy::too_many_arguments)]
pub fn v007ef4a0(sel: &mut F4a0Self, other: &F4a0Other, f: f32,
                 fallback: f64, clock: u32, delegate: &dyn Fn() -> bool,
                 apply: &mut dyn FnMut(i32, f32, bool) -> bool,
                 lookup: &mut Vec<i32>) -> bool {
    if !other.present { return false; }
    let other_is_actor = other.is_actor_like;
    if sel.form_kind.is_none() && sel.base_value == 0.0 && !sel.is_actor_like {
        // self form seam absent (unk10 null in canon)
        if other_is_actor { return delegate(); }
        return false;
    }
    let c1 = if sel.cell_flagged { sel.cell } else { None };
    let mut same = false;
    let hasflag = other.cell.is_some() && other.cell_flagged;
    if !hasflag {
        if c1.is_none() && other.world == sel.world { same = true; }
    } else if other.cell == c1 { same = true; }
    if same {
        let mut v = f;
        let mut flag = false;
        if v == 0.0 {
            if sel.is_special_form {
                v = 20.0;
            } else if sel.is_actor_like {
                if sel.kind9 { v = 90.0; flag = true; }
                else { v = (sel.base_value + 20.0) as f32; }
            } else {
                let add = match sel.form_kind { Some(0x15) | Some(0x1b) | Some(0x20) | Some(0x21) => 0.0, _ => 20.0 };
                v = (sel.base_value + add) as f32;
                if v < 0.0 { v = 0.0; }
            }
        }
        if v == 0.0 { v = fallback as f32; }
        // apply seam receives the entry id seam (0 here), v, !flag, and the
        // canon constant final argument 1 is folded into the seam.
        if apply(0, v, !flag) {
            if sel.stored_index == -1 && sel.has_text {
                sel.stored_index = 0;
                if let Some(t) = sel.text_value {
                    sel.stored_index = clock as i32 - (t as f64 * -1000.0) as u32 as i32;
                }
                if sel.index08 > -1 && sel.index08 < 6 { lookup.push(sel.index08); }
            }
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sel(kind: Option<u8>) -> F4a0Self {
        F4a0Self { world: 1, cell: None, cell_flagged: false, form_kind: kind,
                   is_special_form: false, is_actor_like: false, kind9: false,
                   base_value: 5.0, stored_index: 0, has_text: false, text_value: None, index08: 0 }
    }
    fn other() -> F4a0Other { F4a0Other { present: true, is_actor_like: false, world: 1, cell: None, cell_flagged: false } }
    #[test]
    fn t_ef4a0_value() {
        // type 0x15: v = 5 + 0 = 5; other type: v = 5 + 20 = 25
        let mut seen = 0.0f32;
        let mut apply = |_: i32, v: f32, _: bool| { seen = v; true };
        let mut lk = Vec::new();
        assert!(v007ef4a0(&mut sel(Some(0x15)), &other(), 0.0, 1.0, 0, &|| false, &mut apply, &mut lk));
        assert_eq!(seen, 5.0);
        let mut seen2 = 0.0f32;
        let mut apply2 = |_: i32, v: f32, _: bool| { seen2 = v; true };
        assert!(v007ef4a0(&mut sel(Some(0x10)), &other(), 0.0, 1.0, 0, &|| false, &mut apply2, &mut lk));
        assert_eq!(seen2, 25.0);
    }
    #[test]
    fn t_ef4a0_diff_place() {
        let mut o = other(); o.world = 2;
        let mut lk = Vec::new();
        assert!(!v007ef4a0(&mut sel(Some(0x15)), &o, 0.0, 1.0, 0, &|| false, &mut |_, _, _| true, &mut lk));
    }
    #[test]
    fn t_ef4a0_clamp() {
        let mut s = sel(Some(0x10)); s.base_value = -30.0;
        let mut seen = 0.0f32;
        let mut apply = |_: i32, v: f32, _: bool| { seen = v; true };
        let mut lk = Vec::new();
        v007ef4a0(&mut s, &other(), 0.0, 42.0, 0, &|| false, &mut apply, &mut lk);
        // base+20 = -10 -> clamped 0 -> fallback seam 42
        assert_eq!(seen, 42.0);
    }
}
