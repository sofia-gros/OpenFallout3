pub fn g0045c010_fn_0(env: &mut Env, param_1: i32) -> f32 {
    let mut index: u8 = 0;
    let mut adjusted_param: i32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(3);
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>((((adjusted_param as i32) + (4 as i32)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if ((adjusted_param as i32) != (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    return env.g::<f32>(3);
    __pc = 3;
    }
    5 => {
    __pc = 3;
    }
    6 => {
    let __t1 = ((adjusted_param as i32) + (132 as i32));
    adjusted_param = __t1;
    __pc = 5;
    }
    7 => {
    __pc = 3;
    }
    8 => {
    let __t2 = ((adjusted_param as i32) + (96 as i32));
    adjusted_param = __t2;
    __pc = 7;
    }
    9 => {
    __pc = 3;
    }
    10 => {
    let __t3 = ((adjusted_param as i32) + (116 as i32));
    adjusted_param = __t3;
    __pc = 9;
    }
    11 => {
    __pc = 3;
    }
    12 => {
    let __t4 = ((adjusted_param as i32) + (124 as i32));
    adjusted_param = __t4;
    __pc = 11;
    }
    13 => {
    __pc = 3;
    }
    14 => {
    let __t5 = ((adjusted_param as i32) + (140 as i32));
    adjusted_param = __t5;
    __pc = 13;
    }
    15 => {
    __pc = 3;
    }
    16 => {
    let __t6 = ((adjusted_param as i32) + (148 as i32));
    adjusted_param = __t6;
    __pc = 15;
    }
    17 => {
    let __sw: i64 = ((index as i64) as i64);
    __pc = if __sw == ((2 as i64) as i64) { 16 } else if __sw == ((25 as i64) as i64) { 14 } else if __sw == ((40 as i64) as i64) { 14 } else if __sw == ((1 as i64) as i64) { 12 } else if __sw == ((46 as i64) as i64) { 12 } else if __sw == ((50 as i64) as i64) { 12 } else if __sw == ((27 as i64) as i64) { 10 } else if __sw == ((24 as i64) as i64) { 8 } else if __sw == ((26 as i64) as i64) { 8 } else if __sw == ((29 as i64) as i64) { 6 } else if __sw == ((30 as i64) as i64) { 6 } else { 4 };
    }
    18 => {
    adjusted_param = param_1;
    __pc = 17;
    }
    19 => {
    index = env.fix::<u8>((((param_1 as i32) + (4 as i32)) as u32));
    __pc = 18;
    }
    20 => {
    __pc = if ((param_1 as i32) != (0 as i32)) { 19 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
