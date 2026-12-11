pub fn g00beadd0_fn_0(env: &mut Env, mut p: u32) -> i32 {
    let mut v: i32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 13;
    }
    2 => {
    __pc = 7;
    }
    3 => {
    __pc = 4;
    }
    4 => {
    return 0;
    __pc = 0;
    }
    5 => {
    return v;
    __pc = 3;
    }
    6 => {
    __pc = if ((v as i32) != (0 as i32)) { 5 } else { 3 };
    }
    7 => {
    let __t1 = env.fix::<i32>(p + 44);
    v = __t1;
    __pc = 6;
    }
    8 => {
    return 0;
    __pc = 2;
    }
    9 => {
    __pc = 1;
    }
    10 => {
    __pc = if (p != 0) { 9 } else { 8 };
    }
    11 => {
    let __t2 = (env.fix::<i32>(p + 40) as u32);
    p = __t2;
    __pc = 10;
    }
    12 => {
    __pc = 2;
    }
    13 => {
    __pc = if ((env.fix::<i32>(p + 44) as i32) != (0 as i32)) { 12 } else { 11 };
    }
    14 => {
    __pc = 3;
    }
    15 => {
    __pc = if (p == 0) { 14 } else { 1 };
    }
    16 => {
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return 0;
}
