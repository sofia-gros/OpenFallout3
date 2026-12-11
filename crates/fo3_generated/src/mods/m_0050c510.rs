pub fn g0050c510_m_Init_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0050c510_m_FUN_0050c510_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (90 as u8);
    env.set_fix::<u8>(this_ + 4, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
