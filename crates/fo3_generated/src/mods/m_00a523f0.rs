pub fn g00a523f0_fn_0(env: &mut Env, p: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add((p as u32), (32 as i64)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
