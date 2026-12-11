pub fn g00e62ac0_fn_0(env: &mut Env, seed: u32) -> f32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((result as f32) as f64) * (env.g::<f64>(96) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((result as i32) & (7 as i32));
    result = __t1;
    __pc = 1;
    }
    3 => {
    result = ((12345 as i32) - ((((seed as u32) * (1043968403 as u32 as u32)) as i32) as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
