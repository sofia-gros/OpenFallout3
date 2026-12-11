pub fn g006dac80_fn_0(env: &mut Env, first: u8, second: u8) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((first as u8) == (second as u8))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
