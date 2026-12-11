pub fn g005c87e0_fn_0(env: &mut Env, object: u32) -> i32 {
    let mut result: i32 = 0;
    let mut f: u32 = 0;
    let mut __pc: u32 = 19;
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
    let __t1 = 16;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((((((f as u32) >> ((31) as u32)) as u32) & (1 as u32)) as u8) != 0) { 2 } else { 1 };
    }
    4 => {
    return 9;
    __pc = 3;
    }
    5 => {
    __pc = if ((((((f as u32) >> ((12) as u32)) as u32) & (1 as u32)) as u8) != 0) { 4 } else { 3 };
    }
    6 => {
    return 4;
    __pc = 5;
    }
    7 => {
    __pc = if ((((f as u32) & (1024 as u32)) as u32) > (0 as u32)) { 6 } else { 5 };
    }
    8 => {
    return 14;
    __pc = 7;
    }
    9 => {
    __pc = if ((((((f as u32) >> ((4) as u32)) as u32) & (1 as u32)) as u8) != 0) { 8 } else { 7 };
    }
    10 => {
    return 7;
    __pc = 9;
    }
    11 => {
    __pc = if ((((((f as u32) >> ((9) as u32)) as u32) & (1 as u32)) as u8) != 0) { 10 } else { 9 };
    }
    12 => {
    return (if ((((((f as u32) >> ((9) as u32)) as u32) & (1 as u32)) as u8) != 0) { 8 } else { 13 });
    __pc = 11;
    }
    13 => {
    return 5;
    __pc = 12;
    }
    14 => {
    __pc = if ((((f as u32) & (1024 as u32)) as u32) > (0 as u32)) { 13 } else { 12 };
    }
    15 => {
    __pc = if ((((((f as u32) >> ((6) as u32)) as u32) & (1 as u32)) as u8) != 0) { 14 } else { 11 };
    }
    16 => {
    return (if ((((((f as u32) >> ((8) as u32)) as u32) & (1 as u32)) as u8) != 0) { 12 } else { 11 });
    __pc = 15;
    }
    17 => {
    __pc = if (((((((f as u32) >> ((13) as u32)) as u32) & (7 as u32)) as u8) as i32) > (0 as i32)) { 16 } else { 15 };
    }
    18 => {
    f = env.fix::<u32>(object + 12);
    __pc = 17;
    }
    19 => {
    result = 0;
    __pc = 18;
    }
    _ => { break; }
    }
    }
    return 0;
}
