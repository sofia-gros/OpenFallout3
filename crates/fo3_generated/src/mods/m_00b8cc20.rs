pub fn g00b8cc20_m_AccumulateComponentValues_0(env: &mut Env, this_: u32, mode: i32, component: i32, values: u32, scale: f32) -> () {
    let mut previousContext: i32 = 0;
    let mut index: i32 = 0;
    let mut destination: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = previousContext;
    env.set_g::<i32>(116, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((index as i32) < (2 as i32)) { 11 } else { 1 };
    }
    3 => {
    let __t2 = env.ptr_add(destination, (((38 as i64)) * 4));
    destination = __t2;
    __pc = 2;
    }
    4 => {
    index = ((index) + 1);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    let __t3 = (env.x87_add((env.fix::<f32>((destination + ((25 as u32) * 4))) as f64), env.x87_mul((env.fix::<f32>(values + ((index as u32) * 4)) as f64), (scale as f64))) as f32);
    env.set_fix::<f32>((destination + ((25 as u32) * 4)), __t3);
    __pc = 5;
    }
    7 => {
    __pc = 4;
    }
    8 => {
    let __t4 = (env.x87_add((env.fix::<f32>((destination + ((0 as u32) * 4))) as f64), env.x87_mul((env.fix::<f32>(values + ((index as u32) * 4)) as f64), (scale as f64))) as f32);
    env.set_fix::<f32>((destination + ((0 as u32) * 4)), __t4);
    __pc = 7;
    }
    9 => {
    __pc = 4;
    }
    10 => {
    let __t5 = (env.x87_add((env.fix::<f32>((destination + ((15 as u32) * 4))) as f64), env.x87_mul((env.fix::<f32>(values + ((index as u32) * 4)) as f64), (scale as f64))) as f32);
    env.set_fix::<f32>((destination + ((15 as u32) * 4)), __t5);
    __pc = 9;
    }
    11 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 10 } else if __sw == ((1 as i64) as i64) { 8 } else if __sw == ((3 as i64) as i64) { 6 } else { 4 };
    }
    12 => {
    destination = (env.ptr_add(env.ptr_add((this_ as u32), (((component as i32) * (4 as i32)) as i64)), (180 as i64)) as u32);
    __pc = 11;
    }
    13 => {
    index = 0;
    __pc = 12;
    }
    14 => {
    let __t6 = 39;
    env.set_g::<i32>(116, __t6);
    __pc = 13;
    }
    15 => {
    previousContext = env.g::<i32>(116);
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
