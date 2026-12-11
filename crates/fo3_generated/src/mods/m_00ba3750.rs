pub fn g00ba3750_m_FUN_00ba3750_0(env: &mut Env, this_: u32, state: u8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = state;
    env.set_fix::<u8>(this_ + 2, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
