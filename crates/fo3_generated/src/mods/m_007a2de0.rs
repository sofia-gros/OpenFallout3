pub fn g007a2de0_fn_1(env: &mut Env, self_: u32, key: i32) -> u32 {
    let mut pkResult: u32 = 0;
    let mut i: u32 = 0;
    let mut pkElem: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pkResult;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(self_ + 32) as u32)) { 7 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t1 = pkElem;
    pkResult = __t1;
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(pkElem + 0) + 12) as i32) == (key as i32)) { 5 } else { 2 };
    }
    7 => {
    pkElem = env.ptr_add(env.fix::<u32>(self_ + 28), (((i as i64)) * 20));
    __pc = 6;
    }
    8 => {
    i = (0 as u32);
    __pc = 3;
    }
    9 => {
    pkResult = (0 as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g007a2de0_m_FUN_007a2de0_0(env: &mut Env, this_: u32, arg1: u32, arg2: i32) -> () {
    let mut iKey: i32 = 0;
    let mut pkElem: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = arg2;
    env.set_fix::<i32>(pkElem + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (pkElem != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    pkElem = g007a2de0_fn_1(env, this_, iKey);
    __pc = 2;
    }
    4 => {
    iKey = env.fix::<i32>(arg1 + 12);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
