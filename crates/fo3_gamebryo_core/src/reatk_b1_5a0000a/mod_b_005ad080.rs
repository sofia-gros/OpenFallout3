//! Group B drafts: 0x005ad080, 0x005b9140, 0x005b01f0, 0x005ae9d0, 0x005aef00.

// ---------- 0x005ad080 ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LocationItem {
    pub kind: i8,
    pub id: u32,
}

pub fn resolve_location_item(
    item: &mut LocationItem,
    owner_has_name: bool,
    remap: impl Fn(u32) -> u32,
    resolve_plain: impl Fn(u32) -> Option<u32>,
    resolve_cast: impl Fn(u32, i8) -> Option<u32>,
    reports: &mut Vec<String>,
) {
    if item.kind == 5 {
        return;
    }
    let local = remap(item.id);
    match item.kind {
        4 => {
            if let Some(res) = resolve_plain(local) {
                item.kind = 4;
                item.id = res;
            } else {
                reports.push(if owner_has_name {
                    format!("loc_object_named:{local:08X}")
                } else {
                    format!("loc_object_id:{local:08X}")
                });
                item.kind = 4;
                item.id = 0;
            }
        }
        1 | 0 => {
            let kind = item.kind;
            if let Some(res) = resolve_cast(local, kind) {
                item.kind = kind;
                item.id = res;
            } else {
                let label = if kind == 1 { "loc_cell" } else { "loc_ref" };
                reports.push(if owner_has_name {
                    format!("{label}_named:{local:08X}")
                } else {
                    format!("{label}_id:{local:08X}")
                });
                item.kind = kind;
                item.id = 0;
            }
        }
        _ => {}
    }
}

