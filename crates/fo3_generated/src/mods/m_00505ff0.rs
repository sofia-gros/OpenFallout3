pub fn g00505ff0_m_FUN_00505ff0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u32);
    env.set_fix::<u32>(this_ + 56, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 52, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 48, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
