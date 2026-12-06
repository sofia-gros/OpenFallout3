//! Record loaders.

// 0x00506100 generic record: chunk stream seam
#[derive(Default)]
pub struct Record6100 { pub editor_id: String, pub anam: u32, pub snam: u32, pub rdat: u32, pub bounds_reads: u32 }
pub struct Chunk6100 { pub ty: u32, pub text: String, pub value: u32, pub has_next: bool }
pub fn eval_00506100(rec: &mut Record6100, chunks: &[Chunk6100], events: &mut Vec<String>) -> bool {
    events.push("pre54410".into()); events.push("pre54240".into());
    let mut value: u32 = 0;
    for c in chunks {
        if c.ty == 0 { break; }
        match c.ty {
            0x44494445 => { rec.editor_id = c.text.clone(); }
            0x444e424f => { rec.bounds_reads += 1; }
            0x4d414e41 => { value = c.value; rec.anam = value; }
            0x4d414e53 => { value = 0; value = c.value; rec.snam = value; }
            0x54414452 => { value = 0; value = c.value; rec.rdat = value; }
            _ => {}
        }
        if !c.has_next { break; }
    }
    true
}

// 0x00507890 camera record
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct CamData { pub action: i32, pub location: i32, pub target: i32, pub flags: i32, pub min_time: f32, pub unk14: f32, pub mult: f32, pub max_time: f32, pub cam: f32, pub unk24: f32 }
pub struct Legacy { pub action: i32, pub location: i32, pub target: i32, pub flags: i32, pub player_mult: f32, pub global_mult: f32, pub max_time: f32, pub min_time: f32 }
pub struct Chunk7890 { pub ty: u32, pub text: String, pub value: u32, pub data_size: u32, pub legacy: Legacy, pub data: CamData, pub has_next: bool }
#[derive(Default)]
pub struct Camera { pub data: CamData, pub modifier: u32, pub editor_calls: u32, pub bounds_calls: u32, pub model_calls: u32 }
pub fn eval_00507890(cam: &mut Camera, file_type: u32, chunks: &[Chunk7890], endian: bool, events: &mut Vec<String>) -> bool {
    if file_type != 0x5b { return false; }
    events.push("pre54410".into());
    for c in chunks {
        if c.ty == 0 { break; }
        match c.ty {
            0x44494445 => { cam.editor_calls += 1; }
            0x444e424f => { cam.bounds_calls += 1; }
            0x4c444f4d | 0x54444f4d => { cam.model_calls += 1; }
            0x4d414e4d => { cam.modifier = c.value; }
            0x41544144 => {
                if c.data_size == 32 { let old = &c.legacy; let _ = endian; cam.data.action = old.action; cam.data.location = old.location; cam.data.target = old.target; cam.data.flags = old.flags; cam.data.min_time = old.player_mult; cam.data.mult = old.global_mult; cam.data.max_time = old.max_time; cam.data.cam = old.min_time; }
                else { cam.data = c.data; }
            }
            _ => {}
        }
        if !c.has_next { break; }
    }
    true
}

// 0x0050caf0 texture set
#[derive(Default)]
pub struct TextureSet { pub textures: [Option<String>; 6], pub flags: u32, pub decal_created: bool, pub decal_loads: u32, pub entries: [Option<String>; 6] }
pub struct ChunkCaf0 { pub ty: u32, pub text: String, pub value: u32, pub has_next: bool }
pub fn eval_0050caf0(ts: &mut TextureSet, chunks: &[ChunkCaf0], decal_present: bool, events: &mut Vec<String>) -> bool {
    events.push("pre54410".into()); events.push("pre54240".into());
    let mut has_decal = decal_present;
    for c in chunks {
        if c.ty == 0 { break; }
        match c.ty {
            0x44494445 => { events.push(format!("editor:{}", c.text)); }
            0x444e424f => { events.push("bounds".into()); }
            0x30305854 => ts.textures[0] = Some(c.text.clone()),
            0x31305854 => ts.textures[1] = Some(c.text.clone()),
            0x32305854 => ts.textures[2] = Some(c.text.clone()),
            0x33305854 => ts.textures[3] = Some(c.text.clone()),
            0x34305854 => ts.textures[4] = Some(c.text.clone()),
            0x35305854 => ts.textures[5] = Some(c.text.clone()),
            0x4d414e44 => ts.flags = c.value,
            0x54444f44 => { if !has_decal { ts.decal_created = true; has_decal = true; } ts.decal_loads += 1; }
            _ => {}
        }
        if !c.has_next { break; }
    }
    for i in 0..6 { if let Some(p) = &ts.textures[i] { if !p.is_empty() { ts.entries[i] = Some(p.clone()); } } }
    true
}

// 0x00503970 world reader: fast path + group scan seam model
pub struct Offsets3970 { pub offsets: Option<Vec<u32>>, pub base: u32 }
pub enum GroupAction { SeekInto, SkipNext, RewindFound, SeekNext }
pub struct Header3970 { pub ty: u32, pub group_type: u32, pub label: i32, pub cell_coords: Option<(i32, i32)> }
pub fn eval_00503970_fast(file_present: bool, flag: bool, offsets: Option<&Offsets3970>, index: i32, seeks: &mut Vec<u32>) -> Option<bool> {
    if file_present && flag { if let Some(o) = offsets { if o.offsets.is_some() {
        if index != -1 { let off = o.offsets.as_ref().unwrap()[index as usize]; if off != 0 { seeks.push(off + o.base); return Some(true); } }
        return Some(false);
    } } }
    None
}
pub fn eval_00503970_groups(headers: &[Header3970], block: i32, sub_block: i32, x: i32, y: i32, type_group: u32, type_cell: u32, type_other: u32, actions: &mut Vec<GroupAction>) -> bool {
    let mut found = false; let mut done = false;
    for h in headers { if done { break; }
        if h.ty == type_group {
            let mut skip = true; done = true;
            match h.group_type {
                1 => { skip = false; if block == h.label { skip = false; } if sub_block == h.label { skip = false; } done = false; }
                4 => { if block == h.label { skip = false; } if sub_block == h.label { skip = false; } done = false; }
                5 => { if sub_block == h.label { skip = false; } done = false; }
                6 | 8 | 9 => { done = false; }
                _ => {}
            }
            // canon switch fallthrough: 1 falls through 4,5,6; 4 falls through 5,6; 5 falls through 6. Net effect modelled above:
            // group 1/4/5 all reach case 6 (done=false); group 6/8/9 set done=false directly; others keep done=true.
            if !done { if skip { actions.push(GroupAction::SkipNext); } else { actions.push(GroupAction::SeekInto); } }
        } else if h.ty == type_cell {
            let coords = if h.label & 0x400 != 0 { (0x7fffffff, 0) } else { h.cell_coords.unwrap_or((0, 0)) };
            if coords.0 == x && coords.1 == y { found = true; done = true; actions.push(GroupAction::RewindFound); } else { actions.push(GroupAction::SeekNext); }
        } else if h.ty == type_other { actions.push(GroupAction::SeekNext); }
        else { done = true; }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t6100() { let mut r=Record6100::default(); let mut e=vec![]; let ch=vec![Chunk6100{ty:0x4d414e41,text:String::new(),value:5,has_next:true}, Chunk6100{ty:0x4d414e53,text:String::new(),value:9,has_next:false}]; assert!(eval_00506100(&mut r,&ch,&mut e)); assert_eq!((r.anam,r.snam),(5,9)); }
    #[test] fn t7890() { let mut cam=Camera::default(); let mut e=vec![]; assert!(!eval_00507890(&mut cam,0x5a,&[],false,&mut e)); let ch=vec![Chunk7890{ty:0x41544144,text:String::new(),value:0,data_size:32,legacy:Legacy{action:1,location:2,target:3,flags:4,player_mult:1.5,global_mult:2.0,max_time:8.0,min_time:0.25},data:CamData::default(),has_next:false}]; assert!(eval_00507890(&mut cam,0x5b,&ch,false,&mut e)); assert_eq!(cam.data.min_time,1.5); assert_eq!(cam.data.mult,2.0); assert_eq!(cam.data.cam,0.25); assert_eq!(cam.data.max_time,8.0); }
    #[test] fn tcaf0() { let mut ts=TextureSet::default(); let mut e=vec![]; let ch=vec![ChunkCaf0{ty:0x32305854,text:"tex2.dds".into(),value:0,has_next:false}]; assert!(eval_0050caf0(&mut ts,&ch,false,&mut e)); assert!(ts.entries[2].is_some()); assert!(ts.entries[0].is_none()); }
    #[test] fn t3970() { let mut seeks=vec![]; let o=Offsets3970{offsets:Some(vec![0,100]),base:20}; assert_eq!(eval_00503970_fast(true,true,Some(&o),1,&mut seeks),Some(true)); assert_eq!(seeks,vec![120]); assert_eq!(eval_00503970_fast(true,true,Some(&o),-1,&mut seeks),Some(false));
        let mut acts=vec![]; let hs=vec![Header3970{ty:10,group_type:1,label:0,cell_coords:None}, Header3970{ty:11,group_type:0,label:0,cell_coords:Some((3,4))}]; assert!(eval_00503970_groups(&hs,0,0,3,4,10,11,12,&mut acts)); assert_eq!(acts.len(),2); }
}
