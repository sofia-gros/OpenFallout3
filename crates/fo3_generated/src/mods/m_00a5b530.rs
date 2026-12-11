pub fn g00a5b530_m_FUN_00a5b530_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (513 as u32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (10 as i16);
    env.set_fix::<i16>(((this_ + 0) + ((i as u32) * 16)) + 14, __t1);
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
