pub fn g00631500_m_FUN_00631500_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 256, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = false;
    env.set_fix::<bool>(this_ + 252, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = false;
    env.set_fix::<bool>(this_ + 240, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
