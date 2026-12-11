pub fn g0097efb0_fn_0(env: &mut Env, mut apPair: u32) -> () {
    let mut pA: u32 = 0;
    let mut pBase: u32 = 0;
    let mut iRelOffset: i32 = 0;
    let mut pB: u32 = 0;
    let mut arg: u32 = 0;
    let mut pTarget: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (arg as u32);
    apPair = __t1;
    __pc = 1;
    }
    3 => {
    pTarget = (env.ptr_add(pBase, (iRelOffset as i64)) as u32);
    __pc = 2;
    }
    4 => {
    arg = (env.ptr_add((pA as u32), (env.fix::<i8>(pA + 5) as i64)) as u32);
    __pc = 3;
    }
    5 => {
    pA = env.fix::<u32>(apPair + 0);
    __pc = 4;
    }
    6 => {
    iRelOffset = (env.fix::<i8>(env.ptr_add(pBase, (16 as i64))) as i32);
    __pc = 5;
    }
    7 => {
    pBase = env.ptr_add((pB as u32), (env.fix::<i8>(pB + 5) as i64));
    __pc = 6;
    }
    8 => {
    pB = env.fix::<u32>(apPair + 4);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(apPair + 4) + 4) as i32) == (2 as i32)) { 8 } else { 0 };
    }
    10 => {
    __pc = 9;
    }
    11 => {
    pTarget = (env.ptr_add(pBase, (iRelOffset as i64)) as u32);
    __pc = 10;
    }
    12 => {
    arg = (env.ptr_add((pB as u32), (env.fix::<i8>(pB + 5) as i64)) as u32);
    __pc = 11;
    }
    13 => {
    pB = env.fix::<u32>(apPair + 4);
    __pc = 12;
    }
    14 => {
    iRelOffset = (env.fix::<i8>(env.ptr_add(pBase, (16 as i64))) as i32);
    __pc = 13;
    }
    15 => {
    pBase = env.ptr_add((pA as u32), (env.fix::<i8>(pA + 5) as i64));
    __pc = 14;
    }
    16 => {
    pA = env.fix::<u32>(apPair + 0);
    __pc = 15;
    }
    17 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(apPair + 0) + 4) as i32) == (2 as i32)) { 16 } else { 9 };
    }
    _ => { break; }
    }
    }
}

pub fn g0097efb0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
