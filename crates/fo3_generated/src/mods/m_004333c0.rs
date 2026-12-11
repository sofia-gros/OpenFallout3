pub fn g004333c0_fn_0(env: &mut Env, param_1: i32) -> i32 {
    let mut object: u32 = 0;
    let mut flags: u32 = 0;
    let mut first: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((!((((first as u8) as i32) & (1 as i32)) != 0)) && (!((((flags as u8) as i32) & (1 as i32)) != 0))) { 2 } else { 1 };
    }
    4 => {
    let __t1 = ((flags as u32) >> ((11) as u32));
    flags = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = ((first as u32) >> ((5) as u32));
    first = __t2;
    __pc = 4;
    }
    6 => {
    first = flags;
    __pc = 5;
    }
    7 => {
    flags = env.fix::<u32>(object + 8);
    __pc = 6;
    }
    8 => {
    object = (param_1 as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
