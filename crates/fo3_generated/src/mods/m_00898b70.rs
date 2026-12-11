pub fn g00898b70_m_f_0(env: &mut Env, this_: u32) -> i32 {
    let s: u32 = env.alloc(12);
    let mut hr: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((hr as i32) >= (0 as i32)) { env.fix::<i32>(s + 8) } else { 0 });
    __pc = 0;
    }
    2 => {
    hr = g00898b70_vdisp_1(env, env.fix::<u32>(this_ + 56), s);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    return 0;
    __pc = 3;
    }
    5 => {
    __pc = if (!(env.fix::<u32>(this_ + 56) != PTR_NULL)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00898b70_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
