pub fn g00a89650_fn_0(env: &mut Env, psCompressed: u32, uiUnused: u32, afBase: f32, fHalfRange: f32, pfValues: u32, ItemUpdateArray: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (ItemUpdateArray as u32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (((((((env.fix::<i16>(psCompressed + ((i as u32) * 2)) as f64) / (32767.0f64 as f64)) as f64) * (fHalfRange as f64)) as f64) + (afBase as f64)) as f32);
    env.set_fix::<f32>((pfValues + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
