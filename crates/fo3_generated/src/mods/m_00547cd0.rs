pub fn g00547cd0_m_FUN_00547cd0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u16>(this_ + 6)).swap_bytes();
    env.set_fix::<u16>(this_ + 6, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.fix::<u16>(this_ + 4)).swap_bytes();
    env.set_fix::<u16>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.fix::<u16>(this_ + 2)).swap_bytes();
    env.set_fix::<u16>(this_ + 2, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.fix::<u16>(this_ + 0)).swap_bytes();
    env.set_fix::<u16>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
