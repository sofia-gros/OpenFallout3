pub fn g00422b50_m_FUN_00422b50_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 26, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (236 as u16);
    env.set_fix::<u16>(this_ + 24, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
