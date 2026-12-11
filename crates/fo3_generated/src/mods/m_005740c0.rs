pub fn g005740c0_m_WriteThresholdFlag_0(env: &mut Env, this_: u32, output: u32) -> u32 {
    let mut result: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return output;
    __pc = 0;
    }
    2 => {
    let __t1 = result;
    env.set_fix::<u8>(output, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (1 as u8);
    result = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u8);
    result = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((this_ as u32), (16 as i64)) as u32)) as f64) < (1.0f32 as f64)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
