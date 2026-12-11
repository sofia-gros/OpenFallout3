pub fn g00617ba0_fn_0(env: &mut Env, index: u32) -> bool {
    let mut record: u32 = 0;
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
    __pc = if (((env.fix::<u32>(record + 16) != 0) && (env.fix::<u8>(record + 8) != 0)) && ((env.fix::<f32>(record + 20) as f64) < (1.0f32 as f64))) { 2 } else { 1 };
    }
    4 => {
    record = ((env.obj_base(95, 0) + ((index as u32) * 84)) as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
