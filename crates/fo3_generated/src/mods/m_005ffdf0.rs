pub fn g005ffdf0_m_FUN_005ffdf0_0(env: &mut Env, this_: u32) -> u32 {
    let mut i: u32 = 0;
    let mut value: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return i;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 44) as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = (127 as i8);
    env.set_fix::<i8>(value, __t1);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i8>(value) as i32) <= (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    value = (env.ptr_add(env.fix::<u32>(this_ + 24), (i as i64)) as u32);
    __pc = 5;
    }
    7 => {
    let __t2 = (0 as u32);
    i = __t2;
    __pc = 3;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
