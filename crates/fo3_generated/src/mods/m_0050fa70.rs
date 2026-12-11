pub fn g0050fa70_fn_0(env: &mut Env, thisObj: u32, arg1: u32, arg2: u32, result: u32) -> bool {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    env.print(Str::Lit("GetFurnitureMarkerID >> %0.2f"), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if (env.cell::<i8>(325, ((592 as u32) * 1) as usize) != 0) { 2 } else { 1 };
    }
    4 => {
    let __t1 = ((g0050fa70_vdisp_1(env, env.fix::<u32>(thisObj + 96)) as f32) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((thisObj != PTR_NULL) && g0050fa70_vdisp_2(env, thisObj)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0050fa70_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g0050fa70_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
