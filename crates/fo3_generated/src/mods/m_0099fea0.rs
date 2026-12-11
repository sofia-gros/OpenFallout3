pub fn g0099fea0_m_FUN_0099fea0_0(env: &mut Env, this_: u32, mut src: u32, count: i32, mut dst: u32) -> () {
    let mut i: i32 = 0;
    let mut m: u32 = 0;
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) >= (0 as i32)) { 15 } else { 0 };
    }
    3 => {
    dst = env.ptr_add(dst, 16);
    __pc = 1;
    }
    4 => {
    src = env.ptr_add(src, 2);
    __pc = 3;
    }
    5 => {
    let __t1 = (((env.fix::<u16>(src) as i32) | (1056964608 as i32)) as u32);
    env.set_fix::<u32>(((dst + 12) as u32), __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (env.x87_add((env.fix::<f32>(dst + 12) as f64), env.x87_mul((env.fix::<f32>(((this_ + 32) + ((3 as u32) * 16)) + 12) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(dst + 12, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (env.x87_add((env.fix::<f32>(dst + 8) as f64), env.x87_mul((env.fix::<f32>(((this_ + 32) + ((3 as u32) * 16)) + 8) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(dst + 8, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = (env.x87_add((env.fix::<f32>(dst + 4) as f64), env.x87_mul((env.fix::<f32>(((this_ + 32) + ((3 as u32) * 16)) + 4) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(dst + 4, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = (env.x87_add((env.fix::<f32>(dst + 0) as f64), env.x87_mul((env.fix::<f32>(((this_ + 32) + ((3 as u32) * 16)) + 0) as f64), (s as f64))) as f32);
    env.set_fix::<f32>(dst + 0, __t5);
    __pc = 8;
    }
    10 => {
    s = env.cell::<f32>(77, ((env.fix::<u16>(src) as u32) * 4) as usize);
    __pc = 9;
    }
    11 => {
    let __t6 = env.fix::<f32>(m + 12);
    env.set_fix::<f32>(dst + 12, __t6);
    __pc = 10;
    }
    12 => {
    let __t7 = env.fix::<f32>(m + 8);
    env.set_fix::<f32>(dst + 8, __t7);
    __pc = 11;
    }
    13 => {
    let __t8 = env.fix::<f32>(m + 4);
    env.set_fix::<f32>(dst + 4, __t8);
    __pc = 12;
    }
    14 => {
    let __t9 = env.fix::<f32>(m + 0);
    env.set_fix::<f32>(dst + 0, __t9);
    __pc = 13;
    }
    15 => {
    m = ((this_ + 32) + ((env.cell::<i32>(76, ((env.fix::<u16>(src) as u32) * 4) as usize) as u32) * 16));
    __pc = 14;
    }
    16 => {
    i = ((count as i32) - (1 as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
