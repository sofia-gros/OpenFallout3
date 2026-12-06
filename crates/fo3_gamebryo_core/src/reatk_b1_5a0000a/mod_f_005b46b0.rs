// ---------- 0x005b46b0 ----------
pub fn collect_property_values(
    object: Option<&CollectNode>,
    values: &mut Vec<i32>,
    events: &mut Vec<String>,
) {
    let object = match object {
        None => return,
        Some(o) => o,
    };
    if let Some(props) = &object.properties {
        for prop in props.iter().flatten() {
            let mut unique = true;
            for existing in values.iter().rev() {
                if *existing == *prop {
                    unique = false;
                    break;
                }
            }
            if unique {
                values.push(*prop);
                events.push(format!("append:{prop}"));
            }
        }
    }
    if let Some(children) = &object.children {
        for child in children {
            collect_property_values(Some(child), values, events);
        }
    }
}

pub struct CollectNode {
    pub properties: Option<Vec<Option<i32>>>,
    pub children: Option<Vec<CollectNode>>,
}

