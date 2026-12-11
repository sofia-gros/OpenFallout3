pub fn g005ad670_m_FUN_005ad670_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 12)).swap_bytes();
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.fix::<u32>(this_ + 8)).swap_bytes();
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.fix::<u32>(this_ + 4)).swap_bytes();
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
