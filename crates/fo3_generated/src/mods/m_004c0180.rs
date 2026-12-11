pub fn g004c0180_m_FUN_004c0180_0(env: &mut Env, this_: u32) -> () {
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
    let __t1 = (101 as u8);
    env.set_fix::<u8>(this_ + 4, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
