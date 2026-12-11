pub fn g0055f040_m_FUN_0055f040_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 32)).swap_bytes();
    env.set_fix::<u32>(this_ + 32, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (2 as u32)) { 5 } else { 1 };
    }
    4 => {
    let __t2 = (env.fix::<u32>((this_ + 24) + ((i as u32) * 4))).swap_bytes();
    env.set_fix::<u32>(((this_ + 24) + ((i as u32) * 4)), __t2);
    __pc = 2;
    }
    5 => {
    let __t3 = (env.fix::<u32>((this_ + 16) + ((i as u32) * 4))).swap_bytes();
    env.set_fix::<u32>(((this_ + 16) + ((i as u32) * 4)), __t3);
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
