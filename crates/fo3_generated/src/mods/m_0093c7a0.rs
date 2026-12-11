pub fn g0093c7a0_fn_0(env: &mut Env, arr: u32, key: i32) -> i32 {
    let mut i: i32 = 0;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(arr + 4) as i32)) { 5 } else { 1 };
    }
    4 => {
    return env.fix::<i32>((env.fix::<u32>(arr + 0) + ((i as u32) * 8)) + 4);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i32>((env.fix::<u32>(arr + 0) + ((i as u32) * 8)) + 0) as i32) == (key as i32)) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
