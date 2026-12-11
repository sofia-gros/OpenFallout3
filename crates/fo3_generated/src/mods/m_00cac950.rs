pub fn g00cac950_m_FUN_00cac950_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add((this_ as u32), (16 as i64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
