pub fn g0099d7d0_m_FUN_0099d7d0_0(env: &mut Env, this_: u32, values: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 204) as f64), (env.fix::<f32>(values + ((3 as u32) * 4)) as f64)), (env.fix::<f32>(this_ + 236) as f64)) as f32);
    env.set_fix::<f32>(this_ + 236, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 200) as f64), (env.fix::<f32>(values + ((2 as u32) * 4)) as f64)), (env.fix::<f32>(this_ + 232) as f64)) as f32);
    env.set_fix::<f32>(this_ + 232, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 196) as f64), (env.fix::<f32>(values + ((1 as u32) * 4)) as f64)), (env.fix::<f32>(this_ + 228) as f64)) as f32);
    env.set_fix::<f32>(this_ + 228, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_mul((env.fix::<f32>(this_ + 192) as f64), (env.fix::<f32>(values + ((0 as u32) * 4)) as f64)), (env.fix::<f32>(this_ + 224) as f64)) as f32);
    env.set_fix::<f32>(this_ + 224, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
