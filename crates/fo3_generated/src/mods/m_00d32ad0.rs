pub fn g00d32ad0_fn_0(env: &mut Env, unused: i32, p: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add(p, (16 as i64)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
