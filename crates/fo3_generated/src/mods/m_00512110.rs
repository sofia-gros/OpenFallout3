pub fn g00512110_fn_0(env: &mut Env, ref_: u32, other: u32, unused: i32, result: u32) -> bool {
    let mut flags: u32 = 0;
    let mut destroyed: bool = false;
    let mut __pc: u32 = 9;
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
    env.print(Str::Lit("GetDestroyed >> %.0f"), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if (env.cell::<i8>(234, ((592 as u32) * 1) as usize) != 0) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if destroyed { 4 } else { 3 };
    }
    6 => {
    destroyed = ((((((flags as u32) >> ((23) as u32)) as u32) & (1 as u32)) as u32) != (0 as u32));
    __pc = 5;
    }
    7 => {
    flags = env.fix::<u32>(ref_ + 8);
    __pc = 6;
    }
    8 => {
    __pc = if (ref_ != PTR_NULL) { 7 } else { 3 };
    }
    9 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(result, __t2);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}
