pub fn g008c5410_m_GetChannelName_0(env: &mut Env, this_: u32) -> u32 {
    let mut flags: u8 = 0;
    let mut __pc: u32 = 7;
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
    return env.lit_str(&[83, 69, 76, 70, 95, 73, 76, 76, 85, 77]);
    __pc = 1;
    }
    3 => {
    return env.lit_str(&[83, 80, 69, 67]);
    __pc = 2;
    }
    4 => {
    return env.lit_str(&[68, 73, 70, 70]);
    __pc = 3;
    }
    5 => {
    return env.lit_str(&[65, 77, 66]);
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((((flags as i32) & (7 as i32)) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 5 } else if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((3 as i64) as i64) { 2 } else { 1 };
    }
    7 => {
    flags = env.fix::<u8>((this_ as u32) + 56);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
