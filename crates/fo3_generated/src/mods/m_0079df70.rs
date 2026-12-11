pub fn g0079df70_m_FUN_0079df70_0(env: &mut Env, this_: u32) -> f32 {
    let mut t: f32 = 0.0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    r = (env.x87_sub((env.fix::<f32>(this_ + 24) as f64), (t as f64)) as f32);
    __pc = 1;
    }
    3 => {
    t = (env.x87_sub((env.g::<f32>(25) as f64), (env.fix::<f32>(this_ + 16) as f64)) as f32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
