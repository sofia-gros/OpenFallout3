pub fn g005ead50_m_FUN_005ead50_0(env: &mut Env, this_: u32, a1: i32, a2: i32, a3: i32, pv: u32, index: u16, a6: i32) -> bool {
    let mut p: u32 = 0;
    let mut v: u32 = 0;
    let mut b9: bool = false;
    let mut b4: bool = false;
    let mut b31: bool = false;
    let mut ok: bool = false;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ok;
    __pc = 0;
    }
    2 => {
    ok = ((((((v as u32) >> ((12) as u32)) as u32) & (1 as u32)) as u32) == (0 as u32));
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if b31 { 3 } else { 2 };
    }
    5 => {
    b31 = (((((v as u32) >> ((31) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 4;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if (b4 && (env.fix::<u8>(this_ + 4) != 0)) { 6 } else { 5 };
    }
    8 => {
    b4 = (((((v as u32) >> ((4) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 7;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if b9 { 9 } else { 8 };
    }
    11 => {
    b9 = (((((v as u32) >> ((9) as u32)) as u32) & (1 as u32)) != 0);
    __pc = 10;
    }
    12 => {
    v = env.fix::<u32>(p + ((3 as u32) * 4));
    __pc = 11;
    }
    13 => {
    p = (env.ptr_add((env.fix::<u32>(pv + 60) as u32), (((index as i32) << ((4) as u32)) as i64)) as u32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return false;
}
