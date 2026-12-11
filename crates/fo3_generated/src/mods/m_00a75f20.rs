pub fn g00a75f20_fn_0(env: &mut Env, p: u32, arg1: i32) -> u16 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u16>((env.ptr_add(p, (64 as i64)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
