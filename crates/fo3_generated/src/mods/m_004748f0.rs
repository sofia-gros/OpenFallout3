pub fn g004748f0_m_FUN_004748f0_0(env: &mut Env, this_: u32, first: u32, second: u32) -> i32 {
    let mut result: i32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 18) as u32)) { 5 } else { 1 };
    }
    4 => {
    let __t1 = (i as i32);
    result = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 12) + ((i as u32) * 4)) + 0) as u32) == (first as u32)) && ((env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 12) + ((i as u32) * 4)) + 4) as u32) == (second as u32))) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    7 => {
    result = (-1);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
