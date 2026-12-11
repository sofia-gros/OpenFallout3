pub fn g007398b0_m_RefreshTargetState_1(env: &mut Env, this_: u32) -> () {
    let mut target: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = target;
    env.set_fix::<u32>(this_ + 1036, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = false;
    env.set_fix::<bool>(this_ + 1040, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 1036) != target) { 2 } else { 0 };
    }
    4 => {
    i = ((i) - 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) >= (0 as i32)) { 8 } else { 3 };
    }
    6 => {
    __pc = 3;
    }
    7 => {
    let __t3 = env.fix::<u32>((this_ + 1000) + ((i as u32) * 4));
    target = __t3;
    __pc = 6;
    }
    8 => {
    __pc = if env.fix::<bool>((this_ + 1024) + ((i as u32) * 1)) { 7 } else { 4 };
    }
    9 => {
    i = 5;
    __pc = 5;
    }
    10 => {
    target = (0 as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g007398b0_m_FUN_007398b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = false;
    env.set_fix::<bool>(((this_ + 1024) + ((0 as u32) * 1)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(((this_ + 1000) + ((0 as u32) * 4)), __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
