//! リスト項目追加の族: テンプレートからタイルを作り、並べ替え挿入か末尾追加を行い、
//! 初回項目ならスクロールバーを結び直す。差分は更新呼び出しの組だけ。

/// 追加時の副作用シーム一式。
pub struct AddSeams<'a> {
    pub create_tile: &'a mut dyn FnMut(i32) -> usize,
    pub get_child_int: &'a mut dyn FnMut(usize, u32) -> i32,
    pub set_float: &'a mut dyn FnMut(usize, u32, f32, i32),
    pub set_text: &'a mut dyn FnMut(usize, u32, i32, i32),
    pub insert_sorted: &'a mut dyn FnMut(usize),
    pub append: &'a mut dyn FnMut(usize),
    pub highlight: &'a mut dyn FnMut(usize),
    pub refresh_sorted: &'a mut dyn FnMut(),
    pub refresh_appended: &'a mut dyn FnMut(),
    pub count_items: &'a mut dyn FnMut() -> i32,
    pub parent_get: &'a mut dyn FnMut(i32) -> f32,
    pub visible_items_id: &'a mut dyn FnMut() -> i32,
    pub parent_child: &'a mut dyn FnMut(u32) -> usize,
    pub scrollbar_reset: &'a mut dyn FnMut(usize),
    pub scrollbar_link: &'a mut dyn FnMut(usize, u32, usize, u32),
    pub scrollbar_finish: &'a mut dyn FnMut(usize, i32),
}

/// ID テンプレート版の項目追加（006631f0 / 00663620 / 006647d0 / 0067f1b0 / 0067e850）。
/// 返すのは作ったタイル（作れなければ None）。
#[allow(clippy::too_many_arguments)]
pub fn add_list_item(
    has_parent: bool,
    template_id: i32,
    name_id: i32,
    prop: i32,
    index: i32,
    flags: u8,
    counter: &mut u16,
    default_alpha: f32,
    seams: &mut AddSeams,
) -> Option<usize> {
    if !has_parent || (template_id == 0 && name_id == 0) {
        return None;
    }
    let tile = (seams.create_tile)(if name_id != 0 { name_id } else { template_id });
    if (seams.get_child_int)(tile, 0xfaa) == 0 {
        (seams.set_float)(tile, 0xfaa, default_alpha, 1);
    }
    if prop != 0 {
        (seams.set_text)(tile, 0xfc4, prop, 1);
    }
    if index != 0 {
        (seams.insert_sorted)(tile);
        if flags & 1 != 0 {
            (seams.refresh_sorted)();
        }
    } else {
        (seams.append)(tile);
        if flags & 1 != 0 {
            (seams.highlight)(tile);
            (seams.refresh_appended)();
        }
        let n = *counter;
        *counter = counter.wrapping_add(1);
        (seams.set_float)(tile, 0xfac, n as f32, 1);
    }
    let count = (seams.count_items)();
    if count == 1 {
        let id = (seams.visible_items_id)();
        if (seams.parent_get)(id) > 0.0 {
            let bar = (seams.parent_child)(0xfb0);
            (seams.scrollbar_reset)(bar);
            (seams.scrollbar_link)(bar, 0x7d0, tile, 0xfb0);
            let id = (seams.visible_items_id)();
            let value = (seams.parent_get)(id);
            (seams.set_float)(bar, 0x7d3, value, 1);
            (seams.scrollbar_finish)(bar, 0);
        }
    }
    Some(tile)
}

/// 文字列テンプレート版の項目追加（00662dc0）。
/// 並べ替えキーがある場合は挿入、無い場合は末尾追加になる。
#[allow(clippy::too_many_arguments)]
pub fn add_list_item_sorted_key(
    has_parent: bool,
    has_template_text: bool,
    has_name_text: bool,
    text_present: bool,
    has_sort_key: bool,
    flags: u8,
    counter: &mut u16,
    global_alpha: f32,
    seams: &mut AddSeams,
) -> Option<usize> {
    if !has_parent || (!has_template_text && !has_name_text) {
        return None;
    }
    let tile = (seams.create_tile)(0);
    if (seams.get_child_int)(tile, 0xfaa) == 0 {
        (seams.set_float)(tile, 0xfaa, global_alpha, 1);
    }
    if text_present {
        (seams.set_text)(tile, 0xfc4, 0, 1);
    }
    if has_sort_key {
        (seams.insert_sorted)(tile);
        if flags & 1 != 0 {
            (seams.refresh_sorted)();
        }
    } else {
        (seams.append)(tile);
        if flags & 1 != 0 {
            (seams.highlight)(tile);
            (seams.refresh_appended)();
        }
        let n = *counter;
        *counter = counter.wrapping_add(1);
        (seams.set_float)(tile, 0xfac, n as f32, 1);
    }
    let count = (seams.count_items)();
    if count == 1 {
        let id = (seams.visible_items_id)();
        if (seams.parent_get)(id) > 0.0 {
            let bar = (seams.parent_child)(0xfb0);
            (seams.scrollbar_reset)(bar);
            (seams.scrollbar_link)(bar, 0x7d0, tile, 0xfb0);
            let id = (seams.visible_items_id)();
            let value = (seams.parent_get)(id);
            (seams.set_float)(bar, 0x7d3, value, 1);
            (seams.scrollbar_finish)(bar, 0);
        }
    }
    Some(tile)
}
