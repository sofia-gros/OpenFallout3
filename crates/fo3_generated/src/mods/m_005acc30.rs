pub fn g005acc30_m_FUN_005acc30_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 8)).swap_bytes();
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.fix::<u32>(this_ + 4)).swap_bytes();
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
