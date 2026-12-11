pub fn g006311b0_m_FUN_006311b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 540, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 541, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 100, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
