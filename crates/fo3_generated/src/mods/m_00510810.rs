pub fn g00510810_m_Kind_2(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u8>(this_ + 4) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00510810_fn_1(env: &mut Env, input: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = input;
    result = __t1;
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((g00510810_m_Kind_2(env, input) as i64) as i64);
    __pc = if __sw == ((58 as i64) as i64) { 3 } else if __sw == ((59 as i64) as i64) { 3 } else if __sw == ((60 as i64) as i64) { 3 } else if __sw == ((61 as i64) as i64) { 3 } else if __sw == ((62 as i64) as i64) { 3 } else if __sw == ((63 as i64) as i64) { 3 } else if __sw == ((64 as i64) as i64) { 3 } else { 1 };
    }
    5 => {
    __pc = if (input != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    result = (0 as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00510810_fn_0(env: &mut Env, a: u32, b: u32, c: i32, out: u32) -> bool {
    let mut form: u32 = 0;
    let mut __pc: u32 = 7;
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
    env.print(Str::Global(248), env.fix::<f64>(out));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(165) { 2 } else { 1 };
    }
    4 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(out, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (((a != PTR_NULL) && (form != PTR_NULL)) && (a == form)) { 4 } else { 3 };
    }
    6 => {
    form = g00510810_fn_1(env, b);
    __pc = 5;
    }
    7 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(out, __t2);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}
