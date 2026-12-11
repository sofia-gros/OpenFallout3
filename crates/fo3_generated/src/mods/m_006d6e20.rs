pub fn g006d6e20_fn_0(env: &mut Env, first: u32, second: u32) -> i32 {
    let mut value1: u32 = 0;
    let mut value2: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((value1 as u32) < (value2 as u32))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((value1 as u32) > (value2 as u32)) { 2 } else { 1 };
    }
    4 => {
    value2 = ((env.fix::<u32>(second + 260) as u32) + (env.fix::<u32>(second + 264) as u32));
    __pc = 3;
    }
    5 => {
    value1 = ((env.fix::<u32>(first + 260) as u32) + (env.fix::<u32>(first + 264) as u32));
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
