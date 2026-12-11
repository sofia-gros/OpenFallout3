pub fn g00510330_m_ActorBase_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 28);
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) != (43 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00510330_fn_0(env: &mut Env, object: u32, gender: i32, unused: i32, result: u32) -> bool {
    let mut base: u32 = 0;
    let mut __pc: u32 = 8;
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
    env.print(Str::Global(174), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if ((base != PTR_NULL) && ((env.fix::<i8>(base + 300) as i32) == (gender as i32))) { 4 } else { 3 };
    }
    6 => {
    base = g00510330_m_ActorBase_1(env, object);
    __pc = 5;
    }
    7 => {
    __pc = if (object != PTR_NULL) { 6 } else { 3 };
    }
    8 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}
