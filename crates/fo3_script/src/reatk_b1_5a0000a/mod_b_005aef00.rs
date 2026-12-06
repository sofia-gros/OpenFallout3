// ---------- 0x005aef00 ----------
pub struct FunctionData {
    pub function: usize,
    pub params: Vec<Option<u32>>, // modelled handles; None = null handle
}

pub struct FunctionTable {
    pub num_params: Vec<usize>,
    pub param_type_ids: Vec<Vec<u32>>,
    pub param_categories: Vec<u32>, // indexed by type id
}

pub fn init_function_params(
    owner_present: bool,
    data: Option<&mut FunctionData>,
    table: &FunctionTable,
    is_form_param: impl Fn(&FunctionData, usize) -> bool,
    remap: impl Fn(u32) -> u32,
    resolve: impl Fn(u32) -> Option<u32>,
    cast_magic: impl Fn(u32) -> Option<u32>,
    script_for_param: impl Fn(usize, &FunctionData) -> Option<(u32, Vec<i32>)>, // (script id, var ids)
    reports: &mut Vec<String>,
) {
    if !owner_present {
        return;
    }
    let data = match data {
        None => return,
        Some(d) => d,
    };
    let num_params = table.num_params[data.function];
    for i in 0..num_params {
        if is_form_param(data, i) {
            let form_id = data.params[i].unwrap_or(0);
            if form_id != 0 {
                let form_id = remap(form_id);
                let form = resolve(form_id);
                data.params[i] = form;
                match form {
                    None => reports.push(format!("form_missing:{form_id:08X}")),
                    Some(f) => {
                        let type_id = table.param_type_ids[data.function][i] as usize;
                        if table.param_categories[type_id] == 0xb {
                            let magic = cast_magic(f);
                            data.params[i] = magic;
                            if magic.is_none() {
                                reports.push(format!("magic_missing:{form_id:08X}"));
                            }
                        }
                    }
                }
            }
        } else {
            let ptype = if i < table.param_type_ids[data.function].len() {
                table.param_type_ids[data.function][i]
            } else {
                0xffff_ffff
            };
            if ptype == 0x16 && i > 0 {
                if let Some((script_id, vars)) = script_for_param(i - 1, data) {
                    let wanted = data.params[i].unwrap_or(0) as i32;
                    if !vars.contains(&wanted) {
                        reports.push(format!("var_missing:{wanted}:{script_id}"));
                    }
                }
            }
        }
    }
}

