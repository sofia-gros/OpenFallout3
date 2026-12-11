pub fn g00c8d4a0_m_FUN_00c8d4a0_0(env: &mut Env, this_: u32) -> u32 {
    let mut kind: i32 = 0;
    let mut result: u32 = 0;
    let mut __pc: u32 = 20;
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
    let __t1 = env.obj_base(15, 0);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.obj_base(14, 0);
    result = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    let __t3 = env.obj_base(13, 0);
    result = __t3;
    __pc = 6;
    }
    8 => {
    __pc = 1;
    }
    9 => {
    let __t4 = env.obj_base(12, 0);
    result = __t4;
    __pc = 8;
    }
    10 => {
    __pc = 1;
    }
    11 => {
    let __t5 = env.obj_base(11, 0);
    result = __t5;
    __pc = 10;
    }
    12 => {
    __pc = 1;
    }
    13 => {
    let __t6 = env.obj_base(10, 0);
    result = __t6;
    __pc = 12;
    }
    14 => {
    __pc = 1;
    }
    15 => {
    let __t7 = env.obj_base(9, 0);
    result = __t7;
    __pc = 14;
    }
    16 => {
    __pc = 1;
    }
    17 => {
    let __t8 = env.obj_base(8, 0);
    result = __t8;
    __pc = 16;
    }
    18 => {
    let __sw: i64 = ((kind as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 17 } else if __sw == ((1 as i64) as i64) { 15 } else if __sw == ((2 as i64) as i64) { 13 } else if __sw == ((3 as i64) as i64) { 11 } else if __sw == ((4 as i64) as i64) { 9 } else if __sw == ((5 as i64) as i64) { 7 } else if __sw == ((6 as i64) as i64) { 5 } else if __sw == ((7 as i64) as i64) { 3 } else { 1 };
    }
    19 => {
    result = (0 as u32);
    __pc = 18;
    }
    20 => {
    kind = (env.fix::<i8>((this_ as u32) + 211) as i32);
    __pc = 19;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
