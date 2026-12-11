pub fn g009dc360_m_CheckPositive_0(env: &mut Env, this_: u32, pbPositive: u32) -> u32 {
    let mut b: bool = false;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (pbPositive as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = b;
    env.set_fix::<bool>(pbPositive, __t1);
    __pc = 1;
    }
    3 => {
    b = ((env.fix::<f32>(this_ + 68) as f64) > (0.0f32 as f64));
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
