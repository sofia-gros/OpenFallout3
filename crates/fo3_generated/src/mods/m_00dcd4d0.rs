pub fn g00dcd4d0_fn_0(env: &mut Env, key: u32) -> i32 {
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(key + 0) == 1) { 9 } else { 0 });
    __pc = 0;
    }
    2 => {
    return 8;
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(key + 0) == 2) { 2 } else { 1 };
    }
    4 => {
    return 7;
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(key + 0) == 3) { 4 } else { 3 };
    }
    6 => {
    return 6;
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>(key + 0) == 4) { 6 } else { 5 };
    }
    8 => {
    return 5;
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(key + 0) == 5) { 8 } else { 7 };
    }
    10 => {
    return 4;
    __pc = 9;
    }
    11 => {
    __pc = if (env.fix::<u32>(key + 0) == 6) { 10 } else { 9 };
    }
    12 => {
    return 3;
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(key + 0) == 7) { 12 } else { 11 };
    }
    14 => {
    return 2;
    __pc = 13;
    }
    15 => {
    __pc = if (env.fix::<u32>(key + 0) == 8) { 14 } else { 13 };
    }
    16 => {
    return 1;
    __pc = 15;
    }
    17 => {
    __pc = if (env.fix::<u32>(key + 0) == 9) { 16 } else { 15 };
    }
    _ => { break; }
    }
    }
    return 0;
}
