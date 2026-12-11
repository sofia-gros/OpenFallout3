pub fn g009f22d0_m_FUN_009f22d0_0(env: &mut Env, this_: u32, value: u8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u8>(this_ + 97, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
