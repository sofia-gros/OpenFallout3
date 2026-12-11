pub fn g00cc0e90_fn_0(env: &mut Env, p: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((p as u32) as u32) + (32 as u32));
    __pc = 0;
    }
    2 => {
    return (((p as u32) as u32) + (48 as u32));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(p + 0) as i32) == (4 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
