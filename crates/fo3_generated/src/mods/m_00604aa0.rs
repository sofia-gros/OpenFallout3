pub fn g00604aa0_m_FUN_00604aa0_0(env: &mut Env, this_: u32, t: f32) -> () {
    let mut t2: f32 = 0.0;
    let mut t3: f32 = 0.0;
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_sub((b as f64), (t2 as f64)), (t as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = b;
    env.set_fix::<f32>(this_ + 16, __t2);
    __pc = 1;
    }
    3 => {
    b = (env.x87_sub((t3 as f64), (t2 as f64)) as f32);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_sub((1.0f32 as f64), (a as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = a;
    env.set_fix::<f32>(this_ + 12, __t4);
    __pc = 4;
    }
    6 => {
    a = (((((env.g::<f64>(192) as f64) * (t2 as f64)) as f64) + (((env.g::<f64>(191) as f64) * (t3 as f64)) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    t3 = (env.x87_mul((t2 as f64), (t as f64)) as f32);
    __pc = 6;
    }
    8 => {
    t2 = (env.x87_mul((t as f64), (t as f64)) as f32);
    __pc = 7;
    }
    9 => {
    let __t5 = t;
    env.set_fix::<f32>(this_ + 0, __t5);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
