pub fn g004e9330_m_FUN_004e9330_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut src: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>(src + ((2 as u32) * 4)) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>(src + ((1 as u32) * 4)) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(src + ((0 as u32) * 4)) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.ptr_add(env.fix::<u32>(this_ + 8), (416 as i64)) as u32);
    src = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = (env.obj_base(15, 16) as u32);
    src = __t5;
    __pc = 3;
    }
    6 => {
    __pc = if ((this_ != 0) && (env.fix::<u32>(this_ + 8) != 0)) { 4 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
