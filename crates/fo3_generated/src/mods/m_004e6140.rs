pub fn g004e6140_m_FUN_004e6140_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.obj_base(2, 4);
    __pc = 0;
    }
    2 => {
    return (env.fix::<u32>(this_ + 8) + 416);
    __pc = 1;
    }
    3 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
