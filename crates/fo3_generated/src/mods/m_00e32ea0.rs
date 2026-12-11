pub fn g00e32ea0_fn_0(env: &mut Env, type_: i32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return 3.0517578125e-05f32;
    __pc = 1;
    }
    3 => {
    return 0.0078125f32;
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 3 } else if __sw == ((1 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
