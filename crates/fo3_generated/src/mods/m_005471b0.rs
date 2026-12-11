pub fn g005471b0_m_FUN_005471b0_0(env: &mut Env, this_: u32, a: u8) -> u32 {
    let mut category: u8 = 0;
    let mut found: u32 = 0;
    let mut node: u32 = 0;
    let mut entry: u32 = 0;
    let mut entryTag: u32 = 0;
    let mut wantedTag: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    let __t3 = env.fix::<u32>(node + 4);
    node = __t3;
    __pc = 3;
    }
    3 => {
    __pc = if (!(found != PTR_NULL)) { 13 } else { 1 };
    }
    4 => {
    let __t1 = entry;
    found = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((entryTag as u32) == (wantedTag as u32)) { 4 } else { 2 };
    }
    6 => {
    let __t2 = ((entryTag as u32) + (1 as u32));
    entryTag = __t2;
    __pc = 5;
    }
    7 => {
    wantedTag = (category as u32);
    __pc = 6;
    }
    8 => {
    entryTag = (env.fix::<u8>(entry + 4) as u32);
    __pc = 7;
    }
    9 => {
    __pc = 1;
    }
    10 => {
    __pc = if (entry == 0) { 9 } else { 8 };
    }
    11 => {
    entry = env.fix::<u32>(node + 0);
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    __pc = if (!(node != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    node = (this_ + 72);
    __pc = 3;
    }
    15 => {
    found = (0 as u32);
    __pc = 14;
    }
    16 => {
    category = a;
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
