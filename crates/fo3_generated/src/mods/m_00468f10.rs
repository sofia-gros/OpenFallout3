pub fn g00468f10_fn_0(env: &mut Env, output: u32, source: u32) -> u32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return output;
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.fix::<f32>(source + 8) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(output + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<f32>(source + 4) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(output + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (((env.fix::<f32>(source + 0) as f64) * (0.1428767293691635f64 as f64)) as f32);
    env.set_fix::<f32>(output + 0, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
