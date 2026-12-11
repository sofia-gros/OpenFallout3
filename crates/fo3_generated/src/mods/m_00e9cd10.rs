pub fn g00e9cd10_fn_0(env: &mut Env, afTime: f32, plane: u32, apStart: u32, sphere: u32, apEnd: u32) -> bool {
    let mut dot: f32 = 0.0;
    let mut distance: f32 = 0.0;
    let mut radius: f32 = 0.0;
    let relative: u32 = env.alloc(12);
    let mut speed: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add((distance as f64), env.x87_mul((speed as f64), (afTime as f64))) >= (radius as f64));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((speed as f64) <= (0.0f32 as f64)) { 2 } else { 1 };
    }
    4 => {
    speed = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(plane + 8) as f64), (env.fix::<f32>(relative + 4) as f64)), env.x87_mul((env.fix::<f32>(relative + 0) as f64), (env.fix::<f32>(plane + 4) as f64))), env.x87_mul((env.fix::<f32>(plane + 12) as f64), (env.fix::<f32>(relative + 8) as f64))) as f32);
    __pc = 3;
    }
    5 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(apEnd + 8) as f64), (env.fix::<f32>(apStart + 8) as f64)) as f32);
    env.set_fix::<f32>(relative + 8, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(apEnd + 4) as f64), (env.fix::<f32>(apStart + 4) as f64)) as f32);
    env.set_fix::<f32>(relative + 4, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(apEnd + 0) as f64), (env.fix::<f32>(apStart + 0) as f64)) as f32);
    env.set_fix::<f32>(relative + 0, __t3);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    return true;
    __pc = 8;
    }
    10 => {
    __pc = if ((distance as f64) >= (radius as f64)) { 9 } else { 8 };
    }
    11 => {
    radius = ((-(env.fix::<f32>(sphere + 16) as f64)) as f32);
    __pc = 10;
    }
    12 => {
    distance = (env.x87_sub((dot as f64), (env.fix::<f32>(plane + 16) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    dot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(sphere + 8) as f64), (env.fix::<f32>(plane + 8) as f64)), env.x87_mul((env.fix::<f32>(sphere + 4) as f64), (env.fix::<f32>(plane + 4) as f64))), env.x87_mul((env.fix::<f32>(sphere + 12) as f64), (env.fix::<f32>(plane + 12) as f64))) as f32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return false;
}
