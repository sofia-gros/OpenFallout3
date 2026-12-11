pub fn g00e44be0_m_UpdateValue_0(env: &mut Env, this_: u32, afDelta: f32, b: i32, c: i32, d: i32, e: i32, f: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(this_ + 40) as f64), (afDelta as f64)) as f32);
    env.set_fix::<f32>(this_ + 40, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 40) as f64) > (0.0f32 as f64)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g00e44be0_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
