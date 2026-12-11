pub fn g00dd5630_fn_0(env: &mut Env, apSource: u32, apUnused1: u32, apUnused2: u32, apUnused3: u32, apDest: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>((env.ptr_add((apSource as u32), (16 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((apDest as u32), (16 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>((env.ptr_add((apSource as u32), (12 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((apDest as u32), (12 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>((env.ptr_add((apSource as u32), (8 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((apDest as u32), (8 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u32>((env.ptr_add((apSource as u32), (4 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((apDest as u32), (4 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<u32>((apSource as u32));
    env.set_fix::<u32>((apDest as u32), __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
