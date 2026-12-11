pub fn g00de5360_m_FUN_00de5360_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.ptr_add((this_ as u32), (128 as i64)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
