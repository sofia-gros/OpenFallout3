pub fn g00a9b570_fn_0(env: &mut Env, pkEntries: u32, iIndex: i32, fValue: f32) -> f32 {
    let mut fOld: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return fOld;
    __pc = 0;
    }
    2 => {
    let __t1 = fValue;
    env.set_fix::<f32>((pkEntries + ((iIndex as u32) * 8)) + 0, __t1);
    __pc = 1;
    }
    3 => {
    fOld = env.fix::<f32>((pkEntries + ((iIndex as u32) * 8)) + 0);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
