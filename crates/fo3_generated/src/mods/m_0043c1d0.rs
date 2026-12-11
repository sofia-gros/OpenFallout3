pub fn g0043c1d0_m_FUN_0043c1d0_0(env: &mut Env, this_: u32, index: u32, value: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (value as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 4) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    env.set_fix::<u32>(this_ + 16, ((env.fix::<u32>(this_ + 16)) + 1));
    __pc = 1;
    }
    3 => {
    __pc = if (value != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = ((index as u32) + (1 as u32));
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 3;
    }
    5 => {
    env.set_fix::<u32>(this_ + 16, ((env.fix::<u32>(this_ + 16)) + 1));
    __pc = 1;
    }
    6 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((index as u32) * 4)) != 0)) { 5 } else { 1 };
    }
    7 => {
    env.set_fix::<u32>(this_ + 16, ((env.fix::<u32>(this_ + 16)) - 1));
    __pc = 1;
    }
    8 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((index as u32) * 4)) != 0) { 7 } else { 1 };
    }
    9 => {
    __pc = if (value != PTR_NULL) { 6 } else { 8 };
    }
    10 => {
    __pc = if ((index as u32) >= (env.fix::<u32>(this_ + 12) as u32)) { 4 } else { 9 };
    }
    _ => { break; }
    }
    }
}
