pub fn g00970ed0_m_FUN_00970ed0_0(env: &mut Env, this_: u32, t: u32, tolerance: f32, output: u32) -> () {
    let r: u32 = env.alloc(16);
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>((t + 48) + 12) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 16) + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>((t + 48) + 8) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 16) + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>((t + 48) + 4) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 16) + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>((t + 48) + 0) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 16) + 0, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_sub((env.fix::<f32>((t + 48) + 12) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_sub((env.fix::<f32>((t + 48) + 8) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_sub((env.fix::<f32>((t + 48) + 4) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_sub((env.fix::<f32>((t + 48) + 0) as f64), (env.fix::<f32>(r + 12) as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 0, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_add((env.fix::<f32>(this_ + 16) as f64), (tolerance as f64)) as f32);
    env.set_fix::<f32>(r + 12, __t9);
    let __t10 = __t9;
    env.set_fix::<f32>(r + 8, __t10);
    let __t11 = __t10;
    env.set_fix::<f32>(r + 4, __t11);
    let __t12 = __t11;
    env.set_fix::<f32>(r + 0, __t12);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
