pub fn g00cc4900_m_SpawnedObject_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<u32>(122);
    env.set_g::<u32>(122, ((__t1) + 1));
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00cc4900_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(20);
    g00cc4900_m_SpawnedObject_1(env, __t1);
    return __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
