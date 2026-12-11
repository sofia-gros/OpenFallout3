pub fn g009f85c0_fn_3(env: &mut Env, first: f32, second: f32, third: f32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add((first as f64), (second as f64)), (third as f64)) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g009f85c0_m_Sum3_2(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g009f85c0_fn_3(env, env.fix::<f32>(this_ + 0), env.fix::<f32>(this_ + 4), env.fix::<f32>(this_ + 8));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g009f85c0_m_Add_4(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(v + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(v + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(v + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(v + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_m_Multiply_5(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(v + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(v + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(v + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(v + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_m_SetProduct_6(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(a + 12) as f64), (env.fix::<f32>(b + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_m_SetNegated_7(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((-(env.fix::<f32>(v + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((-(env.fix::<f32>(v + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((-(env.fix::<f32>(v + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((-(env.fix::<f32>(v + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_m_SetRotated_8(env: &mut Env, this_: u32, matrix: u32, v: u32) -> () {
    let mut vx: f32 = 0.0;
    let mut vy: f32 = 0.0;
    let mut vz: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((matrix + 0) + 8) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((matrix + 16) + 8) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((matrix + 32) + 8) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((matrix + 0) + 4) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((matrix + 16) + 4) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((matrix + 32) + 4) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((matrix + 0) + 0) as f64), (vx as f64)), env.x87_mul((env.fix::<f32>((matrix + 16) + 0) as f64), (vy as f64))), env.x87_mul((env.fix::<f32>((matrix + 32) + 0) as f64), (vz as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    vx = env.fix::<f32>(v + 0);
    vy = env.fix::<f32>(v + 4);
    vz = env.fix::<f32>(v + 8);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_m_Set_9(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(v + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(v + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(v + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_fn_1(env: &mut Env, input: u32, context: u32, cursor: u32) -> () {
    let mut output: u32 = 0;
    let mut responseScale: f32 = 0.0;
    let mut bodyA: u32 = 0;
    let mut bodyB: u32 = 0;
    let negative: u32 = env.alloc(16);
    let mut v0: u32 = 0;
    let mut v2: u32 = 0;
    let weightedA: u32 = env.alloc(16);
    let weightedB: u32 = env.alloc(16);
    let mut sum: f32 = 0.0;
    let mut bias: f64 = 0.0;
    let mut dot: f32 = 0.0;
    let mut velocity: f64 = 0.0;
    let mut __pc: u32 = 30;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (11 as u8);
    env.set_fix::<u8>(((output as u32) + ((0 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>((output + 0) + 0) as f64) + (bias as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 0, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (velocity as f32);
    env.set_fix::<f32>((output + 16) + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.ptr_add(output, (((1 as i64)) * 9348));
    env.set_fix::<u32>(cursor, __t4);
    __pc = 3;
    }
    5 => {
    velocity = env.x87_mul((-(dot as f64)), (env.fix::<f32>(context + 28) as f64));
    __pc = 4;
    }
    6 => {
    dot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(v0 + 0) as f64), (env.fix::<f32>(v2 + 0) as f64)), env.x87_mul((env.fix::<f32>(v0 + 4) as f64), (env.fix::<f32>(v2 + 4) as f64))), env.x87_mul((env.fix::<f32>(v0 + 8) as f64), (env.fix::<f32>(v2 + 8) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    let __t5 = (env.x87_div((responseScale as f64), (sum as f64)) as f32);
    env.set_fix::<f32>((output + 0) + 12, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (((sum as f64) + (bias as f64)) as f32);
    sum = __t6;
    __pc = 7;
    }
    9 => {
    bias = 1.1920928955078125e-7f64;
    __pc = 8;
    }
    10 => {
    sum = g009f85c0_m_Sum3_2(env, weightedA);
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    v2 = (input + 32);
    __pc = 16;
    }
    18 => {
    v0 = (input + 0);
    __pc = 17;
    }
    19 => {
    __pc = 18;
    }
    20 => {
    __pc = 18;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    23 => {
    __pc = if (env.fix::<u8>(bodyB + 1) != 0) { 19 } else { 22 };
    }
    24 => {
    __pc = 23;
    }
    25 => {
    __pc = 23;
    }
    26 => {
    __pc = if (env.fix::<u8>(bodyA + 1) != 0) { 24 } else { 25 };
    }
    27 => {
    bodyB = env.fix::<u32>(context + 52);
    __pc = 26;
    }
    28 => {
    bodyA = env.fix::<u32>(context + 48);
    __pc = 27;
    }
    29 => {
    responseScale = env.fix::<f32>(context + 32);
    __pc = 28;
    }
    30 => {
    output = env.fix::<u32>(cursor);
    __pc = 29;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_fn_10(env: &mut Env, d: u32, s: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((-(env.fix::<f32>(s + 12) as f64)) as f32);
    env.set_fix::<f32>(d + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((-(env.fix::<f32>(s + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((-(env.fix::<f32>(s + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((-(env.fix::<f32>(s + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_fn_11(env: &mut Env, base: u32, off: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add(base, (off as i64)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g009f85c0_fn_12(env: &mut Env, d: u32, s: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(s + 12);
    env.set_fix::<f32>(d + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(s + 8);
    env.set_fix::<f32>(d + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(s + 4);
    env.set_fix::<f32>(d + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(s + 0);
    env.set_fix::<f32>(d + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009f85c0_fn_0(env: &mut Env, info: u32, base: u32, arg1: i32, sources: u32, arg3: i32) -> () {
    let mut idx: u32 = 0;
    let mut neg: u32 = 0;
    let mut pos: u32 = 0;
    let planes: u32 = env.alloc(48);
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    pos = (env.cell::<u8>(5, ((idx as u32) * 1) as usize) as u32);
    __pc = 8;
    }
    10 => {
    neg = (env.cell::<u8>(4, ((idx as u32) * 1) as usize) as u32);
    __pc = 9;
    }
    11 => {
    idx = (env.fix::<u8>(info + 2) as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
