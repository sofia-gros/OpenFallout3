pub fn g008a1040_fn_1(env: &mut Env, pfA: u32, pfB: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(pfA) as f64) == (env.fix::<f32>(pfB) as f64)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008a1040_fn_0(env: &mut Env, apRecordA: u32, apRecordB: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<f32>(apRecordA + 4) as f64) == (env.fix::<f32>(apRecordB + 4) as f64));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if (!(g008a1040_fn_1(env, (apRecordA as u32), (apRecordB as u32)) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
