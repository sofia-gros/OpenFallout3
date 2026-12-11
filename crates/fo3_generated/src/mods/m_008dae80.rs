pub fn g008dae80_m_FUN_008dae80_0(env: &mut Env, this_: u32, i: i32, mut v: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<f32>(((this_ + 80) + ((i as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((v as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(((this_ + 80) + ((i as u32) * 4)), __t2);
    __pc = 0;
    }
    3 => {
    let __t3 = (env.x87_add((v as f64), (env.fix::<f32>((this_ + 80) + ((i as u32) * 4)) as f64)) as f32);
    v = __t3;
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<f32>((this_ + 80) + ((i as u32) * 4)) as f64) == (1.17549435e-38f32 as f64)) { 1 } else { 3 };
    }
    _ => { break; }
    }
    }
}
