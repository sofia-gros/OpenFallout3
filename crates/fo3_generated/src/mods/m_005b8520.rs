pub fn g005b8520_fn_0(env: &mut Env, a: u16, b: u16) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((a as u16) == (b as u16))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
