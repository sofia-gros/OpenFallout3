pub fn g00a74bc0_fn_0(env: &mut Env, count: u16, mut in_: u32, mut out: u32, xf: u32) -> () {
    let mut pXf: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t4 = i;
    i = ((__t4) + 1);
    let __t5 = in_;
    in_ = env.ptr_add(__t5, 12);
    let _ = __t5;
    let __t6 = out;
    out = env.ptr_add(__t6, 12);
    let _ = __t6;
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (count as u32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = (env.x87_add(env.x87_mul(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(pXf + 24) as f64), (env.fix::<f32>(in_ + 0) as f64)), env.x87_mul((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>(pXf + 28) as f64))), env.x87_mul((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>(pXf + 32) as f64))), (env.fix::<f32>(xf + 48) as f64)), (env.fix::<f32>(xf + 44) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = (env.x87_add(env.x87_mul(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(pXf + 12) as f64), (env.fix::<f32>(in_ + 0) as f64)), env.x87_mul((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>(pXf + 16) as f64))), env.x87_mul((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>(pXf + 20) as f64))), (env.fix::<f32>(xf + 48) as f64)), (env.fix::<f32>(xf + 40) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_add(env.x87_mul(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(pXf + 0) as f64), (env.fix::<f32>(in_ + 0) as f64)), env.x87_mul((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>(pXf + 4) as f64))), env.x87_mul((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>(pXf + 8) as f64))), (env.fix::<f32>(xf + 48) as f64)), (env.fix::<f32>(xf + 36) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    7 => {
    pXf = xf;
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
