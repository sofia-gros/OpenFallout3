pub fn g00c42060_m_SetArg_0(env: &mut Env, this_: u32, arg: i32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u8>(this_ + 24) as i32) | (2 as i32)) as u8);
    env.set_fix::<u8>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u8>(this_ + 24) as i32) & ((!2) as i32)) as u8);
    env.set_fix::<u8>(this_ + 24, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (0 != 0) { 1 } else { 2 };
    }
    4 => {
    let __t3 = (((env.fix::<u8>(this_ + 24) as i32) | (1 as i32)) as u8);
    env.set_fix::<u8>(this_ + 24, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (((env.fix::<u8>(this_ + 24) as i32) & ((!1) as i32)) as u8);
    env.set_fix::<u8>(this_ + 24, __t4);
    __pc = 3;
    }
    6 => {
    __pc = if (0 != 0) { 4 } else { 5 };
    }
    7 => {
    let __t5 = arg;
    env.set_fix::<i32>(this_ + 8, __t5);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00c42060_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
