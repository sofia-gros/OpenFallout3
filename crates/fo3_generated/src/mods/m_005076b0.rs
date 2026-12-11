pub fn g005076b0_fn_1(env: &mut Env, value: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(value)).swap_bytes();
    env.set_fix::<u32>(value, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g005076b0_m_FUN_005076b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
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
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
