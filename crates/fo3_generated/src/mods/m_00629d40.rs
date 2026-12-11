pub fn g00629d40_fn_0(env: &mut Env, param_1: i32) -> i32 {
    let mut object: u32 = 0;
    let mut value: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((value as i32) == (26 as i32)) || ((value as i32) == (24 as i32))) { 2 } else { 1 };
    }
    4 => {
    value = env.fix::<u8>(env.fix::<u32>(object + 8) + ((4 as u32) * 1));
    __pc = 3;
    }
    5 => {
    __pc = if (object != 0) { 4 } else { 1 };
    }
    6 => {
    object = (param_1 as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
