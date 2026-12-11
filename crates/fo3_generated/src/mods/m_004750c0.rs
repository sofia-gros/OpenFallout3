pub fn g004750c0_fn_0(env: &mut Env, month: i32) -> u16 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.cell::<u16>(27, ((month as u32) * 2) as usize);
    __pc = 0;
    }
    2 => {
    return (0 as u16);
    __pc = 1;
    }
    3 => {
    __pc = if ((month as i32) >= (12 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
