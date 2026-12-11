pub fn g00617be0_m_FUN_00617be0_0(env: &mut Env, this_: u32, index: i32) -> bool {
    let mut entry: u32 = 0;
    let mut __pc: u32 = 4;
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
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i32>(entry + 16) != 0) && (env.fix::<u8>(entry + 8) != 0)) && ((env.fix::<f32>(entry + 20) as f64) == (1.0f32 as f64))) { 2 } else { 1 };
    }
    4 => {
    entry = ((env.obj_base(95, 0) + ((index as u32) * 84)) as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
