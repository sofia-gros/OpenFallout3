pub fn g005ab220_fn_1(env: &mut Env, address: u32) -> () {
    let mut value: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u32>(value) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(value, __t1);
    __pc = 0;
    }
    2 => {
    value = (address as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005ab220_fn_2(env: &mut Env, address: u32) -> () {
    let mut value: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u16>(value)).swap_bytes();
    env.set_fix::<u16>(value, __t1);
    __pc = 0;
    }
    2 => {
    value = (address as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005ab220_m_FUN_005ab220_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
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
    _ => { break; }
    }
    }
}
