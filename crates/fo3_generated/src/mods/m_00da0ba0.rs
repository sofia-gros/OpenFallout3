pub fn g00da0ba0_fn_0(env: &mut Env, result: u32, values: u32) -> u32 {
    let mut flag: u8 = 0;
    let mut __pc: u32 = 6;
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
    let __t1 = flag;
    env.set_fix::<u8>(result, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (1 as u8);
    flag = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u8);
    flag = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if ((((env.fix::<i32>(values + ((0 as u32) * 4)) as i32) == (env.fix::<i32>(values + ((1 as u32) * 4)) as i32)) || ((env.fix::<i32>(values + ((0 as u32) * 4)) as i32) == (env.fix::<i32>(values + ((2 as u32) * 4)) as i32))) || ((env.fix::<i32>(values + ((1 as u32) * 4)) as i32) == (env.fix::<i32>(values + ((2 as u32) * 4)) as i32))) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
