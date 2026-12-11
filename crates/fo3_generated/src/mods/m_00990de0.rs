pub fn g00990de0_m_FUN_00990de0_0(env: &mut Env, this_: u32, out1: u32, out2: u32) -> () {
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>((out2 + ((3 as u32) * 4))) as f64), (env.fix::<f32>(out1 + ((3 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>((out2 + ((2 as u32) * 4))) as f64), (env.fix::<f32>(out1 + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>((out2 + ((1 as u32) * 4))) as f64), (env.fix::<f32>(out1 + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>((out2 + ((0 as u32) * 4))) as f64), (env.fix::<f32>(out1 + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 65532.0f32;
    env.set_fix::<f32>((out2 + ((3 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<f32>((out2 + ((2 as u32) * 4))) as f64) * (65532.0f64 as f64)) as f32);
    env.set_fix::<f32>((out2 + ((2 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (((env.fix::<f32>((out2 + ((1 as u32) * 4))) as f64) * (65532.0f64 as f64)) as f32);
    env.set_fix::<f32>((out2 + ((1 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (((env.fix::<f32>((out2 + ((0 as u32) * 4))) as f64) * (65532.0f64 as f64)) as f32);
    env.set_fix::<f32>((out2 + ((0 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_div((1.0f32 as f64), (env.fix::<f32>(this_ + 104) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((2 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (env.x87_div((1.0f32 as f64), (env.fix::<f32>(this_ + 100) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((1 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.x87_div((1.0f32 as f64), (env.fix::<f32>(this_ + 96) as f64)) as f32);
    env.set_fix::<f32>((out2 + ((0 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = ((-(env.fix::<f32>(this_ + 76) as f64)) as f32);
    env.set_fix::<f32>((out1 + ((3 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = ((-(env.fix::<f32>(this_ + 72) as f64)) as f32);
    env.set_fix::<f32>((out1 + ((2 as u32) * 4)), __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = ((-(env.fix::<f32>(this_ + 68) as f64)) as f32);
    env.set_fix::<f32>((out1 + ((1 as u32) * 4)), __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = ((-(env.fix::<f32>(this_ + 64) as f64)) as f32);
    env.set_fix::<f32>((out1 + ((0 as u32) * 4)), __t15);
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
