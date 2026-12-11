pub fn g007992d0_m_FUN_007992d0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return ((env.fix::<u32>(env.fix::<u32>(this_ + 128) + 208) as u32) > (0 as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 128) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
