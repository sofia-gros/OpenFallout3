pub fn g00bf3960_m_FUN_00bf3960_0(env: &mut Env, this_: u32, apOut: u32, apName: u32) -> () {
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.fix::<f32>(apOut + 12) as f64) - (5.0f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<f32>(apOut + 8) as f64) - (10.0f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (((env.fix::<f32>(apOut + 4) as f64) + (2.5f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 4, __t3);
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    let __t4 = (((env.fix::<f32>(apOut + 12) as f64) - (5.0f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 12, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (((env.fix::<f32>(apOut + 8) as f64) - (3.0f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 8, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (((env.fix::<f32>(apOut + 4) as f64) - (2.5f64 as f64)) as f32);
    env.set_fix::<f32>(apOut + 4, __t6);
    __pc = 7;
    }
    9 => {
    let __sw: i64 = ((env.fix::<i32>(this_ + 8) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 8 } else if __sw == ((7 as i64) as i64) { 4 } else { 0 };
    }
    10 => {
    let __t7 = ((-(30.0f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 12, __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = ((-(15.0f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 4, __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = ((-(25.0f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 12, __t9);
    __pc = 9;
    }
    13 => {
    let __t10 = ((-(12.5f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 4, __t10);
    __pc = 12;
    }
    14 => {
    let __t11 = ((-(20.0f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 12, __t11);
    __pc = 9;
    }
    15 => {
    let __t12 = ((-(10.0f32 as f64)) as f32);
    env.set_fix::<f32>(apOut + 4, __t12);
    __pc = 14;
    }
    16 => {
    __pc = if ((((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (108 as i32)) || ((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (114 as i32))) && (((env.fix::<i8>(apName + ((1 as u32) * 1)) as i32) == (115 as i32)) || ((env.fix::<i8>(apName + ((1 as u32) * 1)) as i32) == (116 as i32)))) { 13 } else { 15 };
    }
    17 => {
    __pc = if (((((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (97 as i32)) || ((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (98 as i32))) || ((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (120 as i32))) || ((env.fix::<i8>(apName + ((0 as u32) * 1)) as i32) == (121 as i32))) { 11 } else { 16 };
    }
    18 => {
    let __t13 = env.fix::<f32>(this_ + 44);
    env.set_fix::<f32>(apOut + 8, __t13);
    __pc = 17;
    }
    19 => {
    let __t14 = 60.0f32;
    env.set_fix::<f32>(apOut + 0, __t14);
    __pc = 18;
    }
    _ => { break; }
    }
    }
}
