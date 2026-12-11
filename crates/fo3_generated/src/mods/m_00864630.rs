pub fn g00864630_m_SetValue_0(env: &mut Env, this_: u32, uiIndex: u32, fValue: f32) -> bool {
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
    let __t1 = fValue;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 16) + ((uiIndex as u32) * 4)), __t1);
    __pc = 2;
    }
    4 => {
    __pc = if ((uiIndex as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
