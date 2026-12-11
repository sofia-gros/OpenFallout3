pub fn g009cd320_fn_2(env: &mut Env, n: u32) -> u32 {
    let mut t: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return t;
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(t + 12) != 0) { 3 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(t + 12);
    t = __t1;
    __pc = 2;
    }
    4 => {
    t = n;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g009cd320_fn_0(env: &mut Env, pNodeA: u32, pNodeB: u32, iCode: i32) -> i32 {
    let mut pTailB: u32 = 0;
    let mut pTailA: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    pTailB = g009cd320_fn_2(env, pNodeB);
    __pc = 2;
    }
    4 => {
    pTailA = g009cd320_fn_2(env, pNodeA);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(pNodeB + 0) + 12) as i32) == (29 as i32)) { 4 } else { 1 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    pTailA = g009cd320_fn_2(env, pNodeA);
    __pc = 6;
    }
    8 => {
    pTailB = g009cd320_fn_2(env, pNodeB);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(pNodeA + 0) + 12) as i32) == (29 as i32)) { 8 } else { 5 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g009cd320_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
