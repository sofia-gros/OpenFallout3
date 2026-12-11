pub fn g0099ddd0_m_add3_1(env: &mut Env, this_: u32, v: u32) -> () {
    let mut vx: f32 = 0.0;
    let mut vy: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(v + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), (vy as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>((v + 0)) as f64), (env.fix::<f32>(this_ + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    4 => {
    vy = env.fix::<f32>(v + 4);
    __pc = 3;
    }
    5 => {
    vx = env.fix::<f32>(v + 0);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g0099ddd0_m_mulT_2(env: &mut Env, this_: u32, v: u32, out: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 0) + 8) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 16) + 8) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 8) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 0) + 4) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 16) + 4) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 4) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 0) + 0) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 16) + 0) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 0) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0099ddd0_m_mul_3(env: &mut Env, this_: u32, v: u32, out: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 32) + 0) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 32) + 4) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 32) + 8) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 0) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 16) + 4) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 16) + 8) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 0) + 0) as f64), (env.fix::<f32>(v + 0) as f64)), env.x87_mul((env.fix::<f32>((this_ + 0) + 4) as f64), (env.fix::<f32>(v + 4) as f64))), env.x87_mul((env.fix::<f32>((this_ + 0) + 8) as f64), (env.fix::<f32>(v + 8) as f64))) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0099ddd0_m_addMul4_4(env: &mut Env, this_: u32, s: f32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 12) as f64), env.x87_mul((env.fix::<f32>(v + 12) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), env.x87_mul((env.fix::<f32>(v + 8) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), env.x87_mul((env.fix::<f32>(v + 4) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 0) as f64), env.x87_mul((env.fix::<f32>(v + 0) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0099ddd0_m_FUN_0099ddd0_0(env: &mut Env, this_: u32, imp: u32, point: u32) -> () {
    let r: u32 = env.alloc(16);
    let torque: u32 = env.alloc(16);
    let a: u32 = env.alloc(16);
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>((this_ + 224) + 12) as f64) + (env.g::<f64>(0) as f64)) as f32);
    env.set_fix::<f32>((this_ + 224) + 12, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 200) as f64), (env.fix::<f32>(a + 8) as f64)) as f32);
    env.set_fix::<f32>(r + 8, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 196) as f64), (env.fix::<f32>(a + 4) as f64)) as f32);
    env.set_fix::<f32>(r + 4, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(this_ + 192) as f64), (env.fix::<f32>(a + 0) as f64)) as f32);
    env.set_fix::<f32>(r + 0, __t4);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    let __t5 = (env.x87_sub(env.x87_mul((env.fix::<f32>(r + 0) as f64), (env.fix::<f32>(imp + 4) as f64)), env.x87_mul((env.fix::<f32>(r + 4) as f64), (env.fix::<f32>(imp + 0) as f64))) as f32);
    env.set_fix::<f32>(torque + 8, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = (env.x87_sub(env.x87_mul((env.fix::<f32>(r + 8) as f64), (env.fix::<f32>(imp + 0) as f64)), env.x87_mul((env.fix::<f32>(r + 0) as f64), (env.fix::<f32>(imp + 8) as f64))) as f32);
    env.set_fix::<f32>(torque + 4, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = (env.x87_sub(env.x87_mul((env.fix::<f32>(r + 4) as f64), (env.fix::<f32>(imp + 8) as f64)), env.x87_mul((env.fix::<f32>(r + 8) as f64), (env.fix::<f32>(imp + 4) as f64))) as f32);
    env.set_fix::<f32>(torque + 0, __t7);
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    let __t8 = (env.x87_sub((env.fix::<f32>(point + 8) as f64), (env.fix::<f32>(this_ + 104) as f64)) as f32);
    env.set_fix::<f32>(r + 8, __t8);
    __pc = 12;
    }
    14 => {
    let __t9 = (env.x87_sub((env.fix::<f32>(point + 4) as f64), (env.fix::<f32>(this_ + 100) as f64)) as f32);
    env.set_fix::<f32>(r + 4, __t9);
    __pc = 13;
    }
    15 => {
    let __t10 = (env.x87_sub((env.fix::<f32>(point + 0) as f64), (env.fix::<f32>(this_ + 96) as f64)) as f32);
    env.set_fix::<f32>(r + 0, __t10);
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
