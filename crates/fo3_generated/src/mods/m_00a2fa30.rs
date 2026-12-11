pub fn g00a2fa30_fn_0(env: &mut Env, self_: u32, arg1: i32, ausIndex: u16) -> u32 {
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
