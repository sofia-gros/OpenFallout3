pub fn g008db440_m_FUN_008db440_0(env: &mut Env, this_: u32, requested: bool) -> () {
    let mut previous: u8 = 0;
    let mut state: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 547, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((previous != 0) && (!(env.fix::<u8>(this_ + 546) != 0))) { 1 } else { 0 };
    }
    3 => {
    let __t2 = (state as u8);
    env.set_fix::<u8>(this_ + 546, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (if ((env.fix::<u8>(this_ + 544) != 0) && requested) { 1 } else { 0 });
    state = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = (previous as i32);
    state = __t4;
    __pc = 3;
    }
    6 => {
    __pc = if (!(env.fix::<u8>(this_ + 67) != 0)) { 4 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    previous = env.fix::<u8>(this_ + 546);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
