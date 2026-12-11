pub fn g00baa3e0_fn_0(env: &mut Env, heap: u32, mut i: i32, lo: i32, item: u32) -> () {
    let mut parent: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = item;
    env.set_fix::<u32>((heap + ((i as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((lo as i32) < (i as i32)) && ((env.fix::<f32>(env.fix::<u32>(heap + ((parent as u32) * 4)) + 44) as f64) > (env.fix::<f32>(item + 44) as f64))) { 5 } else { 1 };
    }
    3 => {
    let __t2 = ((((parent as i32) - (1 as i32)) as i32) / (2 as i32));
    parent = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = parent;
    i = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<u32>(heap + ((parent as u32) * 4));
    env.set_fix::<u32>((heap + ((i as u32) * 4)), __t4);
    __pc = 4;
    }
    6 => {
    parent = ((((i as i32) - (1 as i32)) as i32) / (2 as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
