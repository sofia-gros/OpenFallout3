pub fn g004c4bd0_fn_0(env: &mut Env, value: u32, minimum: f32, maximum: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = maximum;
    env.set_fix::<f32>(value, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = minimum;
    env.set_fix::<f32>(value, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if ((env.fix::<f32>(value) as f64) < (minimum as f64)) { 2 } else { 0 };
    }
    4 => {
    __pc = if ((env.fix::<f32>(value) as f64) > (maximum as f64)) { 1 } else { 3 };
    }
    _ => { break; }
    }
    }
}
