// ---- 0x005aca90: remap a package list --------------------------------------------
// The list is modelled as an item vector with a cursor mirroring the canon
// node walk (see MAPPING.md for the abstraction note).
pub trait PackageListSeams {
    fn owner_file(&mut self, owner: usize) -> usize;
    fn remap_id_for_file(&mut self, id: u32, file: usize);
    fn form_by_id(&mut self, id: u32) -> usize;
    fn cast_package(&mut self, form: usize) -> usize;
    fn owner_detailed_string(&mut self, owner: usize) -> String;
    fn warning(&mut self, id: u32, text: &str);
}

// 0x005aca90
pub fn remap_package_list<S: PackageListSeams>(
    items: &mut Vec<u32>,
    empty: &dyn Fn(usize) -> bool,
    owner: usize,
    seams: &mut S,
) {
    let owner_file = if owner != 0 { seams.owner_file(owner) } else { 0 };
    let mut plast: Option<usize> = None;
    let mut cursor: Option<usize> = if items.is_empty() { None } else { Some(0) };
    while let Some(mut plist) = cursor {
        if empty(plist) {
            break;
        }
        let tempint = items[plist];
        if owner != 0 {
            seams.remap_id_for_file(tempint, owner_file);
        }
        let form = seams.form_by_id(tempint);
        let ppack = seams.cast_package(form);
        if ppack == 0 {
            let text = if owner != 0 {
                seams.owner_detailed_string(owner)
            } else {
                "UNKNOWN form".to_string()
            };
            seams.warning(tempint, &text);
            match plast {
                Some(pl) => {
                    // remove the missing entry at or after plast; canon then
                    // continues at plast's next node (index pl+1 after removal)
                    if let Some(pos) = items[pl..].iter().position(|&v| v == tempint) {
                        items.remove(pl + pos);
                    }
                    cursor = if pl + 1 < items.len() { Some(pl + 1) } else { None };
                }
                None => {
                    items.remove(0);
                    cursor = if items.is_empty() { None } else { Some(0) };
                }
            }
        } else {
            items[plist] = ppack as u32;
            plast = Some(plist);
            plist += 1;
            cursor = if plist < items.len() { Some(plist) } else { None };
        }
    }
}

