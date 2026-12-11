pub fn g00cebe80_fn_0(env: &mut Env, pThis: u32, fScale: f32, pMatrix: u32) -> () {
    let mut fValue: f32 = 0.0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>((pMatrix + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = fValue;
    env.set_fix::<f32>((pMatrix + ((8 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_mul(env.x87_mul((fScale as f64), (env.fix::<f32>(pThis + 8) as f64)), (env.fix::<f32>(pThis + 0) as f64)), (env.fix::<f32>(pMatrix + ((8 as u32) * 4)) as f64)) as f32);
    fValue = __t3;
    __pc = 2;
    }
    4 => {
    let __t4 = fValue;
    env.set_fix::<f32>((pMatrix + ((9 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = fValue;
    env.set_fix::<f32>((pMatrix + ((6 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_add(env.x87_mul(env.x87_mul((fScale as f64), (env.fix::<f32>(pThis + 4) as f64)), (env.fix::<f32>(pThis + 8) as f64)), (env.fix::<f32>(pMatrix + ((6 as u32) * 4)) as f64)) as f32);
    fValue = __t6;
    __pc = 5;
    }
    7 => {
    let __t7 = fValue;
    env.set_fix::<f32>((pMatrix + ((4 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = fValue;
    env.set_fix::<f32>((pMatrix + ((1 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_add(env.x87_mul(env.x87_mul((env.fix::<f32>(pThis + 0) as f64), (fScale as f64)), (env.fix::<f32>(pThis + 4) as f64)), (env.fix::<f32>(pMatrix + ((1 as u32) * 4)) as f64)) as f32);
    fValue = __t9;
    __pc = 8;
    }
    10 => {
    let __t10 = fValue;
    env.set_fix::<f32>((pMatrix + ((10 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.x87_sub((env.fix::<f32>(pMatrix + ((10 as u32) * 4)) as f64), env.x87_mul((fScale as f64), env.x87_add(env.x87_mul((env.fix::<f32>(pThis + 0) as f64), (env.fix::<f32>(pThis + 0) as f64)), env.x87_mul((env.fix::<f32>(pThis + 4) as f64), (env.fix::<f32>(pThis + 4) as f64))))) as f32);
    fValue = __t11;
    __pc = 10;
    }
    12 => {
    let __t12 = fValue;
    env.set_fix::<f32>((pMatrix + ((5 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = (env.x87_sub((env.fix::<f32>(pMatrix + ((5 as u32) * 4)) as f64), env.x87_mul((fScale as f64), env.x87_add(env.x87_mul((env.fix::<f32>(pThis + 0) as f64), (env.fix::<f32>(pThis + 0) as f64)), env.x87_mul((env.fix::<f32>(pThis + 8) as f64), (env.fix::<f32>(pThis + 8) as f64))))) as f32);
    fValue = __t13;
    __pc = 12;
    }
    14 => {
    let __t14 = fValue;
    env.set_fix::<f32>((pMatrix + ((0 as u32) * 4)), __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = (env.x87_sub((env.fix::<f32>(pMatrix + ((0 as u32) * 4)) as f64), env.x87_mul((fScale as f64), env.x87_add(env.x87_mul((env.fix::<f32>(pThis + 8) as f64), (env.fix::<f32>(pThis + 8) as f64)), env.x87_mul((env.fix::<f32>(pThis + 4) as f64), (env.fix::<f32>(pThis + 4) as f64))))) as f32);
    fValue = __t15;
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
