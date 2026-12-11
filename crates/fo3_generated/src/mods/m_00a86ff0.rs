pub fn g00a86ff0_m_SetEntryActive_0(env: &mut Env, this_: u32, index: u32) -> () {
    let mut p: u32 = 0;
    let mut arr: u32 = 0;
    let mut e: u32 = 0;
    let mut v: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(env.ptr_add(p, (204 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((((v as u32) > (0 as u32))) as u8);
    env.set_fix::<u8>(env.ptr_add(e, (8 as i64)), __t2);
    __pc = 1;
    }
    3 => {
    v = env.fix::<u32>((env.ptr_add(e, (4 as i64)) as u32));
    __pc = 2;
    }
    4 => {
    e = env.ptr_add((arr as u32), (((index as u32) * (20 as u32)) as i64));
    __pc = 3;
    }
    5 => {
    arr = env.fix::<u32>((env.ptr_add(p, (196 as i64)) as u32));
    __pc = 4;
    }
    6 => {
    p = (this_ as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
