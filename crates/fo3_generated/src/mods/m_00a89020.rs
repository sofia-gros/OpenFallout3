pub fn g00a89020_m_GetValueAt_0(env: &mut Env, this_: u32, uiIndex: u32) -> f32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 16) + ((uiIndex as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if ((uiIndex as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
