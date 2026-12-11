pub fn g00ade800_fn_0(env: &mut Env) -> i32 {
    let mut __pc: u32 = 3;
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
    __pc = if (((((env.g::<u8>(14) as i32) == (0 as i32)) && ((env.g::<i32>(13) as i32) != (0 as i32))) && (((env.g::<u8>(15) as i32) & (32 as i32)) != 0)) && ((env.g::<i32>(16) as i32) >= (2 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
