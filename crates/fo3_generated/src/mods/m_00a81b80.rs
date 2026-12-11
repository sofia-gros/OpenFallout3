pub fn g00a81b80_fn_0(env: &mut Env, ausLeft: u32, ausRight: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u16>(ausLeft) as u16) > (env.fix::<u16>(ausRight) as u16))) as i32);
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u16>(ausLeft) as u16) < (env.fix::<u16>(ausRight) as u16)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
