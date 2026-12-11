pub fn g0078b910_fn_0(env: &mut Env, x: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return (env.cell::<i8>(59, ((x as u32) * 1) as usize) as i32);
    __pc = 1;
    }
    3 => {
    __pc = if ((x as u32) <= (2 as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
