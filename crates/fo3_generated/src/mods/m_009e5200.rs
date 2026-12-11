pub fn g009e5200_fn_0(env: &mut Env, bits: i32) -> () {
    let mut bytes: i32 = 0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_div((1.0f32 as f64), (v as f64)) as f32);
    env.set_g::<f32>(43, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_g::<f32>(42, __t2);
    __pc = 1;
    }
    3 => {
    v = ((((((bytes as f64) as f64) - (env.g::<f64>(40) as f64)) as f64) / (env.g::<f64>(41) as f64)) as f32);
    __pc = 2;
    }
    4 => {
    bytes = ((bits as i32) / (8 as i32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
