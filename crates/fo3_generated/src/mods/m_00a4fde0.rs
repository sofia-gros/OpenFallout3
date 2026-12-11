pub fn g00a4fde0_fn_0(env: &mut Env, usChannel: u16) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (1 as u32);
    __pc = 1;
    }
    3 => {
    return (4 as u32);
    __pc = 2;
    }
    4 => {
    return (3 as u32);
    __pc = 3;
    }
    5 => {
    let __sw: i64 = ((usChannel as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 4 } else if __sw == ((1 as i64) as i64) { 3 } else if __sw == ((2 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
