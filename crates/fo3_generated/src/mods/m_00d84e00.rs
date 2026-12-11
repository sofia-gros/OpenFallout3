pub fn g00d84e00_fn_0(env: &mut Env) -> () {
    let mut p: u32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 9;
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
    __pc = if ((i as i32) >= (0 as i32)) { 7 } else { 0 };
    }
    3 => {
    p = env.ptr_add(p, 16);
    __pc = 1;
    }
    4 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(p + 12, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(p + 8, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(p + 4, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(p + 0, __t4);
    __pc = 6;
    }
    8 => {
    i = 62;
    __pc = 2;
    }
    9 => {
    p = ((env.obj_base(27, 1008) + 0) + ((0 as u32) * 16));
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
