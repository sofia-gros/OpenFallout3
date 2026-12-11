pub fn g00a461a0_m_FUN_00a461a0_0(env: &mut Env, this_: u32, index: i32, offset: i32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.ptr_add(env.fix::<u32>(env.fix::<u32>(this_ + 36) + ((index as u32) * 4)), (offset as i64));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(this_ + 36) + ((index as u32) * 4)) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
