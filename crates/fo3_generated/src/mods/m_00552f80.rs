pub fn g00552f80_m_f_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.obj_base(0, 1) as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(this_ + 76);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 76) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
