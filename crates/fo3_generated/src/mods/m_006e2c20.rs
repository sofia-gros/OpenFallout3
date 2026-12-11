pub fn g006e2c20_m_FUN_006e2c20_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut mode: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 2;
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = 1;
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = 0;
    result = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = 3;
    result = __t4;
    __pc = 8;
    }
    10 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 9 } else if __sw == ((1 as i64) as i64) { 9 } else if __sw == ((11 as i64) as i64) { 9 } else if __sw == ((2 as i64) as i64) { 7 } else if __sw == ((3 as i64) as i64) { 7 } else if __sw == ((4 as i64) as i64) { 7 } else if __sw == ((5 as i64) as i64) { 5 } else if __sw == ((6 as i64) as i64) { 5 } else if __sw == ((7 as i64) as i64) { 5 } else if __sw == ((8 as i64) as i64) { 3 } else if __sw == ((9 as i64) as i64) { 3 } else if __sw == ((10 as i64) as i64) { 3 } else { 1 };
    }
    11 => {
    mode = (if (env.fix::<u32>(this_ + 4) != PTR_NULL) { ((env.x87_to_i64((env.fix::<f32>(env.fix::<u32>(this_ + 4) + 36) as f64)) as i8) as i32) } else { 7 });
    __pc = 10;
    }
    12 => {
    result = 0;
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}
