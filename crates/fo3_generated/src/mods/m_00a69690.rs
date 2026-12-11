pub fn g00a69690_fn_0(env: &mut Env, afValues: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1.0f32;
    env.set_fix::<f32>((afValues + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<f32>(afValues + ((2 as u32) * 4)) as f64) > (1.0f32 as f64)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = 1.0f32;
    env.set_fix::<f32>((afValues + ((1 as u32) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<f32>(afValues + ((1 as u32) * 4)) as f64) > (1.0f32 as f64)) { 3 } else { 2 };
    }
    5 => {
    let __t3 = 1.0f32;
    env.set_fix::<f32>((afValues + ((0 as u32) * 4)), __t3);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<f32>(afValues + ((0 as u32) * 4)) as f64) > (1.0f32 as f64)) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
}
