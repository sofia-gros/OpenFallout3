pub fn g00614be0_fn_1(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(p + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(p + 48, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00614be0_fn_2(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(p + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(p + 48, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00614be0_fn_0(env: &mut Env) -> () {
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 2;
    }
    2 => {
    __pc = if (n != PTR_NULL) { 12 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<i32>(env.fix::<u32>(it + 0) + 92) != 0) { 5 } else { 8 };
    }
    10 => {
    it = env.fix::<u32>(n + 0);
    __pc = 9;
    }
    11 => {
    return;
    __pc = 10;
    }
    12 => {
    __pc = if ((!(env.fix::<u32>(n + 4) != PTR_NULL)) && (!(env.fix::<u32>(n + 0) != PTR_NULL))) { 11 } else { 10 };
    }
    13 => {
    n = (env.obj_base(82, 1) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
