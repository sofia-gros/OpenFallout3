pub fn g00ba45d0_fn_0(env: &mut Env) -> i32 {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 4;
    }
    2 => {
    return 1;
    __pc = 0;
    }
    3 => {
    return 0;
    __pc = 2;
    }
    4 => {
    __pc = if (!((env.g::<f32>(55) as f64) > env.r24((0) as f64))) { 3 } else { 2 };
    }
    5 => {
    return 1;
    __pc = 1;
    }
    6 => {
    __pc = if ((env.g::<i8>(54) as i32) != (0 as i32)) { 5 } else { 1 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if ((env.g::<i8>(53) as i32) == (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    __pc = 1;
    }
    10 => {
    __pc = if ((((env.g::<u32>(47) as u32) == (env.g::<u32>(48) as u32)) && ((env.g::<u32>(49) as u32) == (env.g::<u32>(50) as u32))) && ((env.g::<u32>(51) as u32) == (env.g::<u32>(52) as u32))) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return 0;
}
