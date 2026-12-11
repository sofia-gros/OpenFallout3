pub fn g005bcd20_fn_0(env: &mut Env, left: u32, right: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<u16>(left) as u16) < (env.fix::<u16>(right) as u16)) { (-1) } else { 0 });
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u16>(left) as u16) > (env.fix::<u16>(right) as u16)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
