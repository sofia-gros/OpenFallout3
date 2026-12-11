pub fn g00be7fa0_m_FUN_00be7fa0_0(env: &mut Env, this_: u32, index: i32, bit: i32, mode: i32) -> i32 {
    let mut first: u32 = 0;
    let mut second6: u32 = 0;
    let mut result5: i32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result5;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 1;
    result5 = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if ((((env.fix::<u8>((first + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) as i32) != (((env.fix::<u8>((second6 + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) as i32)) { 3 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t2 = 1;
    result5 = __t2;
    __pc = 5;
    }
    7 => {
    __pc = if ((!(((env.fix::<u8>((first + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) != 0)) && (((env.fix::<u8>((second6 + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) != 0)) { 6 } else { 5 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t3 = 1;
    result5 = __t3;
    __pc = 8;
    }
    10 => {
    __pc = if ((!(((env.fix::<u8>((second6 + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) != 0)) && (((env.fix::<u8>((first + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) != 0)) { 9 } else { 8 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    let __t4 = 1;
    result5 = __t4;
    __pc = 11;
    }
    13 => {
    __pc = if (((env.fix::<u8>((first + 48) + ((bit as u32) * 1)) as i32) & (128 as i32)) != 0) { 12 } else { 11 };
    }
    14 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 13 } else if __sw == ((1 as i64) as i64) { 10 } else if __sw == ((2 as i64) as i64) { 7 } else if __sw == ((3 as i64) as i64) { 4 } else { 1 };
    }
    15 => {
    result5 = 0;
    __pc = 14;
    }
    16 => {
    second6 = (((this_ + 52) + ((index as u32) * 160)) + 80);
    __pc = 15;
    }
    17 => {
    first = (((this_ + 52) + ((index as u32) * 160)) + 0);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return 0;
}
