pub fn g00a93000_m_FUN_00a93000_0(env: &mut Env, this_: u32, matrix: u32, vector: u32) -> () {
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut z: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_add(env.x87_mul((y as f64), (env.fix::<f32>(matrix + ((7 as u32) * 4)) as f64)), env.x87_mul((x as f64), (env.fix::<f32>(matrix + ((3 as u32) * 4)) as f64))), env.x87_mul((z as f64), (env.fix::<f32>(matrix + ((11 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((y as f64), (env.fix::<f32>(matrix + ((6 as u32) * 4)) as f64)), env.x87_mul((x as f64), (env.fix::<f32>(matrix + ((2 as u32) * 4)) as f64))), env.x87_mul((z as f64), (env.fix::<f32>(matrix + ((10 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((y as f64), (env.fix::<f32>(matrix + ((5 as u32) * 4)) as f64)), env.x87_mul((x as f64), (env.fix::<f32>(matrix + ((1 as u32) * 4)) as f64))), env.x87_mul((z as f64), (env.fix::<f32>(matrix + ((9 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((y as f64), (env.fix::<f32>(matrix + ((4 as u32) * 4)) as f64)), env.x87_mul((x as f64), (env.fix::<f32>(matrix + ((0 as u32) * 4)) as f64))), env.x87_mul((z as f64), (env.fix::<f32>(matrix + ((8 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    z = env.fix::<f32>(vector + ((2 as u32) * 4));
    __pc = 4;
    }
    6 => {
    y = env.fix::<f32>(vector + ((1 as u32) * 4));
    __pc = 5;
    }
    7 => {
    x = env.fix::<f32>(vector + ((0 as u32) * 4));
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
