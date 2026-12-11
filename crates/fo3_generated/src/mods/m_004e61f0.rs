pub fn g004e61f0_m_FUN_004e61f0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.obj_base(15, 16) as u32);
    __pc = 0;
    }
    2 => {
    return (((env.fix::<i32>(this_ + 8) as i32) + (432 as i32)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<i32>(this_ + 8) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
