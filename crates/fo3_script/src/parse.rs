//! Parser / search functions.

// Linked line list node: (has_next, line) ; line = (number, command)
pub struct Line { pub number: u32, pub command: u32 }
pub struct Node { pub line: Option<Line> }

// 0x0051a210 count statements until end-command 17
pub fn eval_0051a210(nodes: &[Node], has_next: &[bool], position: u32, errors: &mut Vec<String>) -> i32 {
    let mut count: i32 = 0; let mut done = false;
    let mut idx = 0usize;
    loop {
        if idx >= nodes.len() { break; }
        let node = &nodes[idx];
        if !has_next[idx] && node.line.is_none() { break; }
        if done { return count; }
        let line = node.line.as_ref().unwrap();
        if line.number > position {
            match line.command {
                18 | 19 | 20 => {}
                16 => { errors.push("err16".into()); return -1; }
                17 => { done = true; }
                65535 => { errors.push(format!("err65535@{}", position)); return -1; }
                _ => { count += 1; }
            }
        }
        idx += 1;
    }
    if !done { errors.push(format!("err-end@{}", position)); return -1; }
    count
}

// 0x0051a2c0 nested count
pub fn eval_0051a2c0(nodes: &[Node], has_next: &[bool], position: u32, errors: &mut Vec<String>) -> i32 {
    let mut count: i32 = 0; let mut depth: i32 = 0; let mut done = false;
    let mut idx = 0usize;
    loop {
        if idx >= nodes.len() { break; }
        let node = &nodes[idx];
        if !has_next[idx] && node.line.is_none() { break; }
        if done { return count; }
        let line = node.line.as_ref().unwrap();
        if line.number > position {
            match line.command {
                18 | 19 | 20 => {}
                22 => { depth += 1; count += 1; if depth >= 10 { errors.push("err-depth10".into()); return -1; } }
                23 | 24 => { if depth == 0 { done = true; } else { count += 1; } }
                25 => { if depth == 0 { done = true; } else { depth -= 1; count += 1; } }
                65535 => { errors.push("err65535".into()); return -1; }
                _ => { count += 1; }
            }
        }
        idx += 1;
    }
    if !done { errors.push(format!("err-end@{}", position)); return -1; }
    count
}

// 0x00502d60 bounds record reader. Chunk stream seam: (type, pair, reader_flag, alloc_result_index)
pub struct BoundsOwner { pub min_x: f32, pub min_y: f32, pub max_x: f32, pub max_y: f32 }
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct PairF { pub x: f32, pub y: f32 }
pub struct Chunk2d60 { pub ty: u32, pub pair: (u32, u32), pub reader_flag: bool, pub has_next: bool }
pub fn eval_00502d60(o: &mut BoundsOwner, chunks: &[Chunk2d60], swap_bytes: bool, results: &mut Vec<(PairF, PairF)>) -> bool {
    // results entries created on alloc; store lower/upper into a fresh entry per canon alloc call
    let mut iter = chunks.iter(); let first = match iter.next() { None => return true, Some(c) => c };
    let mut ty = first.ty; let mut cur = first;
    if ty != 0 {
        loop {
            match ty {
                0x304d414e => { let mut lower = PairF{ x: f32::from_bits(if swap_bytes { cur.pair.0.swap_bytes() } else { cur.pair.0 }), y: f32::from_bits(if swap_bytes { cur.pair.1.swap_bytes() } else { cur.pair.1 }) };
                    let _ = &mut lower; o.min_x = if o.min_x < lower.x { o.min_x } else { lower.x }; o.min_y = if o.min_y < lower.y { o.min_y } else { lower.y };
                    if cur.reader_flag { results.push((lower, PairF::default())); } }
                0x394d414e => { let upper = PairF{ x: f32::from_bits(if swap_bytes { cur.pair.0.swap_bytes() } else { cur.pair.0 }), y: f32::from_bits(if swap_bytes { cur.pair.1.swap_bytes() } else { cur.pair.1 }) };
                    o.max_x = if o.max_x > upper.x { o.max_x } else { upper.x }; o.max_y = if o.max_y > upper.y { o.max_y } else { upper.y };
                    if cur.reader_flag { results.push((PairF::default(), upper)); } }
                _ => {}
            }
            if !cur.has_next { break; }
            match iter.next() { None => break, Some(n) => { cur = n; ty = n.ty; if ty == 0 { break; } } }
        }
    }
    true
}

// 0x00516010 form-in-list search
pub struct Entry16010 { pub form_id: u32, pub world_id: u32, pub coords: u32 }
pub struct SearchNode { pub has_next: bool, pub data: Option<Entry16010> }
pub enum FormKind { Cell { flags24: u32, form_id: u32, world: Option<(u32, u32)> }, WorldForm { form_id: u32 }, Ref { parent_interior: Option<u32>, world: Option<(u32, u32)> } }
pub fn eval_00516010(kind: &FormKind, list: &[SearchNode]) -> bool {
    let (form_id, world_id, coords) = match kind {
        FormKind::Cell { flags24, form_id, world } => { if flags24 & 1 != 0 { (*form_id, 0, 0) } else { match world { None => return false, Some((wid, c)) => (0, *wid, *c) } } }
        FormKind::WorldForm { form_id } => (*form_id, 0, 0),
        FormKind::Ref { parent_interior, world } => { if let Some(cid) = parent_interior { (*cid, 0, 0) } else { match world { None => return false, Some((wid, c)) => (0, *wid, *c) } } }
    };
    for node in list {
        if !node.has_next && node.data.is_none() { break; }
        let e = node.data.as_ref().unwrap();
        if form_id != 0 { if e.form_id == form_id { return true; } }
        else if world_id != 0 && e.world_id == world_id && e.coords == coords { return true; }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn nodes(cmds: &[(u32,u32)]) -> (Vec<Node>, Vec<bool>) { let n=cmds.len(); (cmds.iter().map(|(num,c)| Node{line:Some(Line{number:*num,command:*c})}).collect(), (0..n).map(|i| i+1<n).collect()) }
    #[test] fn ta210() { let mut e=vec![]; let (n,h)=nodes(&[(5,1),(6,17)]); assert_eq!(eval_0051a210(&n,&h,0,&mut e),1); let (n,h)=nodes(&[(5,16)]); assert_eq!(eval_0051a210(&n,&h,0,&mut e),-1); let (n,h)=nodes(&[(0,1),(6,17)]); assert_eq!(eval_0051a210(&n,&h,0,&mut e),0); }
    #[test] fn ta2c0() { let mut e=vec![]; let (n,h)=nodes(&[(1,22),(2,25),(3,23)]); assert_eq!(eval_0051a2c0(&n,&h,0,&mut e),2); let deep: Vec<(u32,u32)> = (1..=10).map(|i|(i,22)).collect(); let (n,h)=nodes(&deep); assert_eq!(eval_0051a2c0(&n,&h,0,&mut e),-1); }
    #[test] fn t2d60() { let mut o=BoundsOwner{min_x:5.0,min_y:5.0,max_x:0.0,max_y:0.0}; let mut res=vec![]; let chunks=vec![Chunk2d60{ty:0x304d414e,pair:(3.0f32.to_bits(),7.0f32.to_bits()),reader_flag:false,has_next:true}, Chunk2d60{ty:0x394d414e,pair:(9.0f32.to_bits(),1.0f32.to_bits()),reader_flag:false,has_next:false}]; assert!(eval_00502d60(&mut o,&chunks,false,&mut res)); assert_eq!((o.min_x,o.min_y,o.max_x,o.max_y),(3.0,5.0,9.0,1.0)); }
    #[test] fn t16010() { let list=vec![SearchNode{has_next:true,data:Some(Entry16010{form_id:7,world_id:0,coords:0})}, SearchNode{has_next:false,data:None}]; assert!(eval_00516010(&FormKind::WorldForm{form_id:7},&list)); assert!(!eval_00516010(&FormKind::Cell{flags24:0,form_id:1,world:None},&list)); assert!(eval_00516010(&FormKind::Ref{parent_interior:Some(7),world:None},&list)); }
}
