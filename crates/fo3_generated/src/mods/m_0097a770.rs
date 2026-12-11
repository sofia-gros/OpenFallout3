pub fn g0097a770_fn_0(env: &mut Env, kind: u32) -> u32 {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.obj_base(11, 0);
    __pc = 0;
    }
    2 => {
    return env.obj_base(10, 0);
    __pc = 1;
    }
    3 => {
    return env.obj_base(9, 0);
    __pc = 2;
    }
    4 => {
    return env.obj_base(8, 0);
    __pc = 3;
    }
    5 => {
    return env.obj_base(7, 0);
    __pc = 4;
    }
    6 => {
    return env.obj_base(6, 0);
    __pc = 5;
    }
    7 => {
    return env.obj_base(5, 0);
    __pc = 6;
    }
    8 => {
    return env.obj_base(4, 0);
    __pc = 7;
    }
    9 => {
    return env.obj_base(3, 0);
    __pc = 8;
    }
    10 => {
    return env.obj_base(2, 0);
    __pc = 9;
    }
    11 => {
    return env.obj_base(1, 0);
    __pc = 10;
    }
    12 => {
    return env.obj_base(0, 0);
    __pc = 11;
    }
    13 => {
    let __sw: i64 = ((kind as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 12 } else if __sw == ((1 as i64) as i64) { 11 } else if __sw == ((2 as i64) as i64) { 10 } else if __sw == ((3 as i64) as i64) { 9 } else if __sw == ((6 as i64) as i64) { 8 } else if __sw == ((7 as i64) as i64) { 7 } else if __sw == ((8 as i64) as i64) { 6 } else if __sw == ((9 as i64) as i64) { 5 } else if __sw == ((10 as i64) as i64) { 4 } else if __sw == ((12 as i64) as i64) { 3 } else if __sw == ((13 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
