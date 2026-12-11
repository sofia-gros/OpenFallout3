pub fn g00a88ac0_fn_0(env: &mut Env, auiValue: u32) -> u32 {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((auiValue as u32) + (1 as u32));
    __pc = 0;
    }
    2 => {
    return (1024 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((auiValue as u32) < (1024 as u32)) { 2 } else { 1 };
    }
    4 => {
    return (512 as u32);
    __pc = 3;
    }
    5 => {
    __pc = if ((auiValue as u32) < (512 as u32)) { 4 } else { 3 };
    }
    6 => {
    return (255 as u32);
    __pc = 5;
    }
    7 => {
    __pc = if ((auiValue as u32) < (255 as u32)) { 6 } else { 5 };
    }
    8 => {
    return (128 as u32);
    __pc = 7;
    }
    9 => {
    __pc = if ((auiValue as u32) < (128 as u32)) { 8 } else { 7 };
    }
    10 => {
    return (64 as u32);
    __pc = 9;
    }
    11 => {
    __pc = if ((auiValue as u32) < (64 as u32)) { 10 } else { 9 };
    }
    12 => {
    return (32 as u32);
    __pc = 11;
    }
    13 => {
    __pc = if ((auiValue as u32) < (32 as u32)) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
    return 0;
}
