pub fn g00914ad0_m_ResetTriple_0(env: &mut Env, this_: u32) -> () {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(this_ + 8, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 0;
    }
    2 => {
    value = (((0.0f64 as f64) / (env.g::<f64>(0) as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t3 = ((-(1.0f32 as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
