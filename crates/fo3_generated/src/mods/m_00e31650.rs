pub fn g00e31650_fn_0(env: &mut Env, count: i32, array: u32, first: f32, last: f32) -> () {
    let mut values: u32 = 0;
    let mut i: i32 = 0;
    let mut limit: i32 = 0;
    let mut j: i32 = 0;
    let mut output: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((i as i32) < (count as i32)) { 4 } else { 0 };
    }
    2 => {
    i = ((i) + 1);
    __pc = 1;
    }
    3 => {
    output = env.ptr_add(output, 4);
    __pc = 2;
    }
    4 => {
    let __t1 = (env.x87_add(env.x87_mul(env.x87_div(((i as f32) as f64), ((count as f32) as f64)), env.x87_sub((last as f64), (first as f64))), (first as f64)) as f32);
    env.set_fix::<f32>(output, __t1);
    __pc = 3;
    }
    5 => {
    output = env.ptr_add(values, (((i as i64)) * 4));
    __pc = 4;
    }
    6 => {
    __pc = if ((i as i32) < (count as i32)) { 5 } else { 0 };
    }
    7 => {
    __pc = if ((i as i32) < (limit as i32)) { 13 } else { 6 };
    }
    8 => {
    let __t2 = ((j as i32) + (4 as i32));
    j = __t2;
    __pc = 7;
    }
    9 => {
    let __t3 = ((i as i32) + (4 as i32));
    i = __t3;
    __pc = 8;
    }
    10 => {
    let __t4 = (env.x87_add(env.x87_mul(env.x87_div(((((i as i32) + (3 as i32)) as f32) as f64), ((count as f32) as f64)), env.x87_sub((last as f64), (first as f64))), (first as f64)) as f32);
    env.set_fix::<f32>((values + ((((i as i32) + (3 as i32)) as u32) * 4)), __t4);
    __pc = 9;
    }
    11 => {
    let __t5 = (env.x87_add(env.x87_mul(env.x87_div(((j as f32) as f64), ((count as f32) as f64)), env.x87_sub((last as f64), (first as f64))), (first as f64)) as f32);
    env.set_fix::<f32>((values + ((((i as i32) + (2 as i32)) as u32) * 4)), __t5);
    __pc = 10;
    }
    12 => {
    let __t6 = (env.x87_add(env.x87_mul(env.x87_div(((((j as i32) - (1 as i32)) as f32) as f64), ((count as f32) as f64)), env.x87_sub((last as f64), (first as f64))), (first as f64)) as f32);
    env.set_fix::<f32>((values + ((((i as i32) + (1 as i32)) as u32) * 4)), __t6);
    __pc = 11;
    }
    13 => {
    let __t7 = (env.x87_add(env.x87_mul(env.x87_div(((i as f32) as f64), ((count as f32) as f64)), env.x87_sub((last as f64), (first as f64))), (first as f64)) as f32);
    env.set_fix::<f32>((values + ((i as u32) * 4)), __t7);
    __pc = 12;
    }
    14 => {
    j = 3;
    __pc = 13;
    }
    15 => {
    limit = ((count as i32) - (3 as i32));
    __pc = 14;
    }
    16 => {
    __pc = if ((((count as i32) - (1 as i32)) as i32) >= (4 as i32)) { 15 } else { 6 };
    }
    17 => {
    i = 1;
    __pc = 16;
    }
    18 => {
    let __t8 = last;
    env.set_fix::<f32>((values + ((count as u32) * 4)), __t8);
    __pc = 17;
    }
    19 => {
    let __t9 = first;
    env.set_fix::<f32>(values, __t9);
    __pc = 18;
    }
    20 => {
    values = env.fix::<u32>(array);
    __pc = 19;
    }
    _ => { break; }
    }
    }
}
