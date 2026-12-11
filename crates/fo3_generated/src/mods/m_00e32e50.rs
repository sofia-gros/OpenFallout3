pub fn g00e32e50_fn_1(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(81);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_2(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(80);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_3(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(79);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_4(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(78);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_5(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(77);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_6(env: &mut Env) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(76);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e32e50_fn_0(env: &mut Env, type_: i32) -> f32 {
    let mut __pc: u32 = 8;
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
    return g00e32e50_fn_1(env);
    __pc = 1;
    }
    3 => {
    return g00e32e50_fn_2(env);
    __pc = 2;
    }
    4 => {
    return g00e32e50_fn_3(env);
    __pc = 3;
    }
    5 => {
    return g00e32e50_fn_4(env);
    __pc = 4;
    }
    6 => {
    return g00e32e50_fn_5(env);
    __pc = 5;
    }
    7 => {
    return g00e32e50_fn_6(env);
    __pc = 6;
    }
    8 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((4 as i64) as i64) { 7 } else if __sw == ((3 as i64) as i64) { 6 } else if __sw == ((0 as i64) as i64) { 5 } else if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 3 } else if __sw == ((5 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
