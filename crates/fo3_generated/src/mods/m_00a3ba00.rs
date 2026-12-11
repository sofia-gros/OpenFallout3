pub fn g00a3ba00_fn_0(env: &mut Env, apValues: u32, piIndex: u32) -> u32 {
    let mut idx: i32 = 0;
    let mut uiFlag: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return uiFlag;
    __pc = 0;
    }
    2 => {
    let __t1 = idx;
    env.set_fix::<i32>(piIndex, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (32 as u32);
    uiFlag = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = 2;
    idx = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(apValues + ((2 as u32) * 4)) as f64) > (env.fix::<f32>(apValues + ((idx as u32) * 4)) as f64)) { 4 } else { 2 };
    }
    6 => {
    let __t4 = (128 as u32);
    uiFlag = __t4;
    __pc = 5;
    }
    7 => {
    let __t5 = 0;
    idx = __t5;
    __pc = 6;
    }
    8 => {
    let __t6 = (64 as u32);
    uiFlag = __t6;
    __pc = 5;
    }
    9 => {
    let __t7 = 1;
    idx = __t7;
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>(apValues + ((0 as u32) * 4)) as f64) > (env.fix::<f32>(apValues + ((1 as u32) * 4)) as f64)) { 7 } else { 9 };
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}
