pub fn g00ae1410_fn_0(env: &mut Env, pLeft: u32, pRight: u32) -> i32 {
    let mut x: f32 = 0.0;
    let mut y: f32 = 0.0;
    let mut __pc: u32 = 7;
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
    __pc = if ((x as f64) < (y as f64)) { 2 } else { 1 };
    }
    4 => {
    return (-1);
    __pc = 3;
    }
    5 => {
    __pc = if ((x as f64) > (y as f64)) { 4 } else { 3 };
    }
    6 => {
    y = env.fix::<f32>((env.ptr_add((env.fix::<i32>(pRight + ((0 as u32) * 4)) as u32), (12 as i64)) as u32));
    __pc = 5;
    }
    7 => {
    x = env.fix::<f32>((env.ptr_add((env.fix::<i32>(pLeft + ((0 as u32) * 4)) as u32), (12 as i64)) as u32));
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
