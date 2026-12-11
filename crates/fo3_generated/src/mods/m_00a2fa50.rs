pub fn g00a2fa50_fn_0(env: &mut Env, self_: u32, arg1: i32, ausIndex: u16, a: bool, b: bool, c: f32, d: u8) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add(env.fix::<u32>(self_ + 52), (((ausIndex as i32) * (48 as i32)) as i64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
