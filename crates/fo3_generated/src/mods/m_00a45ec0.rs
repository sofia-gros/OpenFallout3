pub fn g00a45ec0_fn_0(env: &mut Env, bytes: i32, stride: i32, data: u32) -> i32 {
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((i as i32) + (stride as i32));
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i32>(data + ((i as u32) * 4)) as i32) < (0 as i32)) { 3 } else { 1 };
    }
    3 => {
    let __t1 = ((i as i32) - (stride as i32));
    i = __t1;
    __pc = 2;
    }
    4 => {
    i = ((n as i32) - (((n as i32) % (stride as i32)) as i32));
    __pc = 2;
    }
    5 => {
    n = ((bytes as i32) / (4 as i32));
    __pc = 4;
    }
    6 => {
    return 0;
    __pc = 5;
    }
    7 => {
    __pc = if ((bytes as i32) == (0 as i32)) { 6 } else { 5 };
    }
    _ => { break; }
    }
    }
    return 0;
}
