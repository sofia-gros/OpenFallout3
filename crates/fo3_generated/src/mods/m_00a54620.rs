pub fn g00a54620_m_ComputeRequiredSize_0(env: &mut Env, this_: u32, provider: u32) -> i32 {
    let mut count: i32 = 0;
    let mut capacity: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((capacity as i32) * (224 as i32)) as i32) + (((count as i32) * (20 as i32)) as i32));
    __pc = 0;
    }
    2 => {
    capacity = (if env.fix::<bool>(this_ + 28) { 4096 } else { count });
    __pc = 1;
    }
    3 => {
    count = ((g00a54620_vdisp_1(env, provider) as i32) + (env.fix::<i32>(this_ + 12) as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a54620_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
