pub fn g006ad8f0_m_FUN_006ad8f0_0(env: &mut Env, this_: u32, a: i32, scale: u32, offset: u32, d: i32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(offset, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (offset != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = 1.0f32;
    env.set_fix::<f32>(scale, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (scale != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
