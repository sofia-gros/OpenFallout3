pub fn g00bfb4d0_m_FUN_00bfb4d0_0(env: &mut Env, this_: u32, index: u32, value: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(((this_ + 8836) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
