pub fn g0091ba60_m_FUN_009a1a00_1(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1;
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0091ba60_m_FUN_0091ba60_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.01f32;
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
