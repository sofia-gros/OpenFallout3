pub fn g00602020_m_FUN_00602020_0(env: &mut Env, this_: u32, v: u16, low: u16, high: u16, x: u8, y: u8, z: u8) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = false;
    env.set_fix::<bool>(this_ + 82, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = z;
    env.set_fix::<u8>(this_ + 81, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = y;
    env.set_fix::<u8>(this_ + 80, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = x;
    env.set_fix::<u8>(this_ + 79, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = ((v as u16) > (high as u16));
    env.set_fix::<bool>(this_ + 78, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = ((v as u16) >= (low as u16));
    env.set_fix::<bool>(this_ + 77, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (v as u8);
    env.set_fix::<u8>(this_ + 76, __t7);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
