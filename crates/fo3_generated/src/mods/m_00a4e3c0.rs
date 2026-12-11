pub fn g00a4e3c0_fn_0(env: &mut Env, src: u32, middle: i32, out: u32) -> () {
    let mut dst: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.ptr_add((dst as u32), (32 as i64)) as u32);
    env.set_fix::<u32>(out, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (24 as u8);
    env.set_fix::<u8>(((dst as u32) + ((0 as u32) * 1)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(dst + ((0 as u32) * 4)) as f64) + (env.g::<f64>(37) as f64)) as f32);
    env.set_fix::<f32>((dst + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = middle;
    env.set_fix::<i32>(((dst as u32) + ((4 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(src + ((3 as u32) * 4));
    env.set_fix::<f32>((dst + ((3 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(src + ((2 as u32) * 4));
    env.set_fix::<f32>((dst + ((2 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(src + ((1 as u32) * 4));
    env.set_fix::<f32>((dst + ((1 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(src + ((0 as u32) * 4));
    env.set_fix::<f32>((dst + ((0 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    dst = (env.fix::<u32>(out) as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
