pub fn g00a85520_m_FUN_00a85520_0(env: &mut Env, this_: u32, afOut: u32, scale: f32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((8 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((8 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((7 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((7 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((6 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((6 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((5 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((5 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((4 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((4 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((3 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((3 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((2 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((2 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_mul((env.fix::<f32>((this_ as u32) + ((1 as u32) * 4)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((afOut + ((1 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_mul((env.fix::<f32>((this_ as u32)) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>(afOut, __t9);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
