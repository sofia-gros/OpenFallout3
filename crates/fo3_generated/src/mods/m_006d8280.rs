pub fn g006d8280_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u16>(a + 10) as u16) < (env.fix::<u16>(b + 10) as u16))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u16>(a + 10) as u16) > (env.fix::<u16>(b + 10) as u16)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
