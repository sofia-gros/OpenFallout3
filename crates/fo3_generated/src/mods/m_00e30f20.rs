pub fn g00e30f20_fn_0(env: &mut Env, a: i32, aiMiddleBits: i32, aiHighBits: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((((((aiHighBits as i32) << ((4) as u32)) as i32) | (aiMiddleBits as i32)) as i32) << ((1) as u32)) as i32) << ((1) as u32)) as i32) | (a as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
