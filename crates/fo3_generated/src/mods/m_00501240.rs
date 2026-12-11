pub fn g00501240_fn_0(env: &mut Env, x: i16, y: i16) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((x as i32) << ((16) as u32)) as i32) | ((y as u16) as i32)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
