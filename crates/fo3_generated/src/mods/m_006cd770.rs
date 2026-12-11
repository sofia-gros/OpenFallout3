pub fn g006cd770_fn_1(env: &mut Env, value: u32) -> u32 {
    let mut size: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return size;
    __pc = 0;
    }
    2 => {
    let __t1 = (1 as u32);
    size = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (2 as u32);
    size = __t2;
    __pc = 1;
    }
    4 => {
    let __t3 = (4 as u32);
    size = __t3;
    __pc = 1;
    }
    5 => {
    __pc = if ((value as u32) < (1073741824 as u32)) { 4 } else { 1 };
    }
    6 => {
    __pc = if ((value as u32) < (16384 as u32)) { 3 } else { 5 };
    }
    7 => {
    __pc = if ((value as u32) < (64 as u32)) { 2 } else { 6 };
    }
    8 => {
    size = (0 as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g006cd770_fn_0(env: &mut Env, value: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((g006cd770_fn_1(env, value) as u32) + (1 as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
