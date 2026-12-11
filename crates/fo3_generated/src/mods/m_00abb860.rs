pub fn g00abb860_fn_0(env: &mut Env, value: i16) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((value as i32) == (1 as i32)) { env.g::<i32>(165) } else { 0 });
    __pc = 0;
    }
    2 => {
    return env.g::<i32>(164);
    __pc = 1;
    }
    3 => {
    __pc = if ((value as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
