pub fn g005bae40_fn_1(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u16>(p)).swap_bytes();
    env.set_fix::<u16>(p, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g005bae40_fn_2(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(p)).swap_bytes();
    env.set_fix::<u32>(p, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g005bae40_m_FUN_005bae40_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
