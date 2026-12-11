pub fn g00c9e610_fn_2(env: &mut Env, entity: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(entity + 784);
    __pc = 1;
    }
    3 => {
    __pc = if (entity != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00c9e610_m_GetEntity_3(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.ptr_add(((this_ + 8) as u32), (env.fix::<i8>(this_ + 16) as i64)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00c9e610_fn_0(env: &mut Env, source: u32, pair: u32, unused: u32) -> () {
    let event: u32 = env.alloc(64);
    let mut entity: u32 = 0;
    let mut world: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    world = g00c9e610_fn_2(env, entity);
    __pc = 1;
    }
    3 => {
    entity = (g00c9e610_m_GetEntity_3(env, pair) as u32);
    __pc = 2;
    }
    4 => {
    let __t1 = pair;
    env.set_fix::<u32>(event + 40, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = source;
    env.set_fix::<u32>(event + 32, __t2);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00c9e610_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
