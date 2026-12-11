pub fn g00924b40_m_FUN_00924b40_0(env: &mut Env, this_: u32, q: u32) -> () {
    let mut x2: f32 = 0.0;
    let mut y2: f32 = 0.0;
    let mut z2: f32 = 0.0;
    let mut xx: f32 = 0.0;
    let mut xy: f32 = 0.0;
    let mut xz: f32 = 0.0;
    let mut yy: f32 = 0.0;
    let mut yz: f32 = 0.0;
    let mut zz: f32 = 0.0;
    let mut wx: f32 = 0.0;
    let mut wy: f32 = 0.0;
    let mut wz: f32 = 0.0;
    let mut __pc: u32 = 24;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(((this_ + 0) + ((11 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_sub((1.0f32 as f64), env.x87_add((xx as f64), (yy as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((10 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub((yz as f64), (wx as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((9 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((xz as f64), (wy as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((8 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>(((this_ + 0) + ((7 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_add((yz as f64), (wx as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((6 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_sub((1.0f32 as f64), env.x87_add((xx as f64), (zz as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((5 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_sub((xy as f64), (wz as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((4 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 0.0f32;
    env.set_fix::<f32>(((this_ + 0) + ((3 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (env.x87_sub((xz as f64), (wy as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((2 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.x87_add((xy as f64), (wz as f64)) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((1 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (env.x87_sub((1.0f32 as f64), env.x87_add((yy as f64), (zz as f64))) as f32);
    env.set_fix::<f32>(((this_ + 0) + ((0 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    wz = (env.x87_mul((env.fix::<f32>(q + ((3 as u32) * 4)) as f64), (z2 as f64)) as f32);
    __pc = 12;
    }
    14 => {
    wy = (env.x87_mul((env.fix::<f32>(q + ((3 as u32) * 4)) as f64), (y2 as f64)) as f32);
    __pc = 13;
    }
    15 => {
    wx = (env.x87_mul((env.fix::<f32>(q + ((3 as u32) * 4)) as f64), (x2 as f64)) as f32);
    __pc = 14;
    }
    16 => {
    zz = (env.x87_mul((env.fix::<f32>(q + ((2 as u32) * 4)) as f64), (z2 as f64)) as f32);
    __pc = 15;
    }
    17 => {
    yz = (env.x87_mul((env.fix::<f32>(q + ((1 as u32) * 4)) as f64), (z2 as f64)) as f32);
    __pc = 16;
    }
    18 => {
    yy = (env.x87_mul((env.fix::<f32>(q + ((1 as u32) * 4)) as f64), (y2 as f64)) as f32);
    __pc = 17;
    }
    19 => {
    xz = (env.x87_mul((env.fix::<f32>(q + ((0 as u32) * 4)) as f64), (z2 as f64)) as f32);
    __pc = 18;
    }
    20 => {
    xy = (env.x87_mul((env.fix::<f32>(q + ((0 as u32) * 4)) as f64), (y2 as f64)) as f32);
    __pc = 19;
    }
    21 => {
    xx = (env.x87_mul((env.fix::<f32>(q + ((0 as u32) * 4)) as f64), (x2 as f64)) as f32);
    __pc = 20;
    }
    22 => {
    z2 = (env.x87_add((env.fix::<f32>(q + ((2 as u32) * 4)) as f64), (env.fix::<f32>(q + ((2 as u32) * 4)) as f64)) as f32);
    __pc = 21;
    }
    23 => {
    y2 = (env.x87_add((env.fix::<f32>(q + ((1 as u32) * 4)) as f64), (env.fix::<f32>(q + ((1 as u32) * 4)) as f64)) as f32);
    __pc = 22;
    }
    24 => {
    x2 = (env.x87_add((env.fix::<f32>(q + ((0 as u32) * 4)) as f64), (env.fix::<f32>(q + ((0 as u32) * 4)) as f64)) as f32);
    __pc = 23;
    }
    _ => { break; }
    }
    }
}
