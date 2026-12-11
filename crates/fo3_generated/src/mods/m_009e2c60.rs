pub fn g009e2c60_m_FUN_009e2c60_0(env: &mut Env, this_: u32, src: u32, out: u32) -> () {
    let mut o: u32 = 0;
    let mut in_: u32 = 0;
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) >= (0 as i32)) { 10 } else { 0 };
    }
    3 => {
    o = env.ptr_add(o, 16);
    __pc = 1;
    }
    4 => {
    in_ = env.ptr_add(in_, 16);
    __pc = 3;
    }
    5 => {
    let __t1 = (env.x87_sub((d as f64), (env.fix::<f32>(in_ + 12) as f64)) as f32);
    env.set_fix::<f32>(o + 12, __t1);
    __pc = 4;
    }
    6 => {
    d = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(in_ + 0) as f64), (env.fix::<f32>((this_ + 16) + 0) as f64)), env.x87_mul((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>((this_ + 16) + 4) as f64))), env.x87_mul((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>((this_ + 16) + 8) as f64))), (env.fix::<f32>((this_ + 16) + 12) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    let __t2 = env.fix::<f32>((this_ + 16) + 12);
    env.set_fix::<f32>(o + 12, __t2);
    __pc = 6;
    }
    8 => {
    let __t3 = env.fix::<f32>((this_ + 16) + 8);
    env.set_fix::<f32>(o + 8, __t3);
    __pc = 7;
    }
    9 => {
    let __t4 = env.fix::<f32>((this_ + 16) + 4);
    env.set_fix::<f32>(o + 4, __t4);
    __pc = 8;
    }
    10 => {
    let __t5 = env.fix::<f32>((this_ + 16) + 0);
    env.set_fix::<f32>(o + 0, __t5);
    __pc = 9;
    }
    11 => {
    i = ((n as i32) - (1 as i32));
    __pc = 2;
    }
    12 => {
    n = env.fix::<i32>(src + 4);
    __pc = 11;
    }
    13 => {
    in_ = env.fix::<u32>(src + 0);
    __pc = 12;
    }
    14 => {
    o = out;
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
