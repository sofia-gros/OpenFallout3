pub fn g00ca6620_fn_0(env: &mut Env, p: u32, arg1: i32) -> f32 {
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return v;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>((env.ptr_add((env.fix::<u32>((env.ptr_add((p as u32), (8 as i64)) as u32)) as u32), (128 as i64)) as u32));
    v = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 1.0f32;
    v = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((p != PTR_NULL) && (env.fix::<u32>((env.ptr_add((p as u32), (8 as i64)) as u32)) != PTR_NULL)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
