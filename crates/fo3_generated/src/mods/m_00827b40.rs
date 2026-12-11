pub fn g00827b40_fn_0(env: &mut Env, mut pQuads: u32, mut count: u32) -> () {
    let mut p: u32 = 0;
    let mut t: u32 = 0;
    let mut c: u8 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    count = ((count) - 1);
    __pc = if (((count) - 1) != 0) { 11 } else { 0 };
    }
    2 => {
    let __t1 = env.ptr_add(p, (4 as i64));
    p = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = pQuads;
    pQuads = env.ptr_add(__t2, 4);
    __pc = 2;
    }
    4 => {
    let __t3 = c;
    env.set_fix::<u8>(pQuads + 2, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (t as u8);
    env.set_fix::<u8>(pQuads + 1, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<u8>(pQuads + 1);
    c = __t5;
    __pc = 5;
    }
    7 => {
    let __t6 = (env.fix::<u8>(pQuads + 2) as u32);
    t = __t6;
    __pc = 6;
    }
    8 => {
    let __t7 = c;
    env.set_fix::<u8>((p + ((3 as u32) * 1)), __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (t as u8);
    env.set_fix::<u8>(pQuads + 0, __t8);
    __pc = 8;
    }
    10 => {
    c = env.fix::<u8>(pQuads + 0);
    __pc = 9;
    }
    11 => {
    t = (env.fix::<u8>(pQuads + 3) as u32);
    __pc = 10;
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if ((count as u32) <= (0 as u32)) { 12 } else { 11 };
    }
    14 => {
    p = (pQuads as u32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
