pub fn g007f9990_fn_0(env: &mut Env, value: u32) -> u32 {
    let mut __pc: u32 = 19;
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
    return (1024 as u32);
    __pc = 1;
    }
    3 => {
    return (512 as u32);
    __pc = 1;
    }
    4 => {
    __pc = if ((value as u32) > (512 as u32)) { 2 } else { 3 };
    }
    5 => {
    return (256 as u32);
    __pc = 1;
    }
    6 => {
    __pc = if ((value as u32) > (256 as u32)) { 4 } else { 5 };
    }
    7 => {
    return (128 as u32);
    __pc = 1;
    }
    8 => {
    __pc = if ((value as u32) > (128 as u32)) { 6 } else { 7 };
    }
    9 => {
    return (64 as u32);
    __pc = 1;
    }
    10 => {
    return (32 as u32);
    __pc = 1;
    }
    11 => {
    __pc = if ((value as u32) > (32 as u32)) { 9 } else { 10 };
    }
    12 => {
    __pc = if ((value as u32) > (64 as u32)) { 8 } else { 11 };
    }
    13 => {
    return (16 as u32);
    __pc = 1;
    }
    14 => {
    return (8 as u32);
    __pc = 1;
    }
    15 => {
    __pc = if ((value as u32) > (8 as u32)) { 13 } else { 14 };
    }
    16 => {
    return (4 as u32);
    __pc = 1;
    }
    17 => {
    __pc = if ((value as u32) > (2 as u32)) { 16 } else { 1 };
    }
    18 => {
    __pc = if ((value as u32) > (4 as u32)) { 15 } else { 17 };
    }
    19 => {
    __pc = if ((value as u32) > (16 as u32)) { 12 } else { 18 };
    }
    _ => { break; }
    }
    }
    return 0;
}
