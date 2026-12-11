pub fn g00468d00_m_FUN_00468d00_0(env: &mut Env, this_: u32) -> () {
    let mut sumSq: f32 = 0.0;
    let mut rooted: f32 = 0.0;
    let mut len: f32 = 0.0;
    let mut eps: f32 = 0.0;
    let mut inv: f32 = 0.0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (inv as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    4 => {
    inv = (env.x87_div((1.0f32 as f64), (len as f64)) as f32);
    __pc = 3;
    }
    5 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 8, __t4);
    __pc = 0;
    }
    6 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(this_ + 0, __t6);
    __pc = 6;
    }
    8 => {
    __pc = if ((len as f64) > (eps as f64)) { 4 } else { 7 };
    }
    9 => {
    eps = 0.000001f32;
    __pc = 8;
    }
    10 => {
    len = rooted;
    __pc = 9;
    }
    11 => {
    rooted = (((sumSq as f64)).sqrt() as f32);
    __pc = 10;
    }
    12 => {
    sumSq = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
