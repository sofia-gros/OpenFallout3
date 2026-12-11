pub fn g009e5a70_m_setAdd_1(env: &mut Env, this_: u32, p: u32, q: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(p + 12) as f64), (env.fix::<f32>(q + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(p + 8) as f64), (env.fix::<f32>(q + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(p + 4) as f64), (env.fix::<f32>(q + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(p + 0) as f64), (env.fix::<f32>(q + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009e5a70_m_FUN_009e5a70_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>(out + 12) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(out + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>(out + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(out + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((env.fix::<f32>(out + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
