pub fn g008f3850_m_UpdateCountdown_0(env: &mut Env, this_: u32) -> () {
    let mut callee: u32 = 0;
    let mut data: u32 = 0;
    let mut flags: u32 = 0;
    let mut argument: u32 = 0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    return;
    __pc = 1;
    }
    3 => {
    __pc = if (argument == 0) { 2 } else { 1 };
    }
    4 => {
    argument = env.fix::<u32>(this_ + 36);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    __pc = if (((flags as u32) != (8 as u32)) && ((flags as u32) != (29 as u32))) { 5 } else { 4 };
    }
    7 => {
    let __t1 = ((flags as u32) & (7 as u32));
    flags = __t1;
    __pc = 6;
    }
    8 => {
    flags = (if (data != PTR_NULL) { env.fix::<u32>((env.ptr_add(data, (28 as i64)) as u32)) } else { (0 as u32) });
    __pc = 7;
    }
    9 => {
    let __t2 = env.ptr_add(data, (16 as i64));
    data = __t2;
    __pc = 8;
    }
    10 => {
    __pc = if (data != 0) { 9 } else { 8 };
    }
    11 => {
    data = env.fix::<u32>(callee + 8);
    __pc = 10;
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if (callee == 0) { 12 } else { 11 };
    }
    14 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 40, __t3);
    __pc = 13;
    }
    15 => {
    callee = env.fix::<u32>(this_ + 16);
    __pc = 14;
    }
    16 => {
    return;
    __pc = 15;
    }
    17 => {
    __pc = if ((env.fix::<i32>(this_ + 40) as i32) > (0 as i32)) { 16 } else { 15 };
    }
    18 => {
    let __t4 = env.fix::<i32>(this_ + 40);
    env.set_fix::<i32>(this_ + 40, ((__t4) - 1));
    __pc = 17;
    }
    _ => { break; }
    }
    }
}

pub fn g008f3850_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
