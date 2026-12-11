pub fn g00c50f30_m_GetEntryValue_0(env: &mut Env, this_: u32, aiIndex: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: i32 = 0;
    let mut p: u32 = 0;
    let mut t: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = t;
    r = __t1;
    __pc = 1;
    }
    3 => {
    t = env.fix::<i32>(p);
    __pc = 2;
    }
    4 => {
    p = env.ptr_add((env.fix::<u32>((env.ptr_add(this_, (160 as i64)) as u32)) as u32), (((v as i64)) * 4));
    __pc = 3;
    }
    5 => {
    __pc = if ((v as i32) != ((-1) as i32)) { 4 } else { 1 };
    }
    6 => {
    v = env.fix::<i32>((env.fix::<u32>((env.ptr_add(this_, (172 as i64)) as u32)) as u32) + ((aiIndex as u32) * 4));
    __pc = 5;
    }
    7 => {
    __pc = if ((aiIndex as u32) < (env.fix::<u32>((env.ptr_add(this_, (176 as i64)) as u32)) as u32)) { 6 } else { 1 };
    }
    8 => {
    r = 0;
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
