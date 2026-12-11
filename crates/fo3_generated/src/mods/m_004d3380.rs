pub fn g004d3380_m_FUN_004d3380_0(env: &mut Env, this_: u32) -> u8 {
    let mut value: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = (((value as i32) & (1 as i32)) as u8);
    value = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (((value as i32) >> ((6) as u32)) as u8);
    value = __t2;
    __pc = 2;
    }
    4 => {
    return (1 as u8);
    __pc = 3;
    }
    5 => {
    __pc = if (((value as i32) & (32 as i32)) != 0) { 4 } else { 3 };
    }
    6 => {
    value = env.fix::<u8>(this_ + 36);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
