pub fn g005007f0_fn_0(env: &mut Env, first: u32, second: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>(first + 4) as u32) < (env.fix::<u32>(second + 4) as u32))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(first + 4) as u32) > (env.fix::<u32>(second + 4) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
