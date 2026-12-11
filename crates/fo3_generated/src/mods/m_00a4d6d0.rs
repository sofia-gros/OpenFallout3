pub fn g00a4d6d0_m_HashStringModulo_0(env: &mut Env, this_: u32, mut acString: u32) -> u32 {
    let mut h: u32 = 0;
    let mut c: i8 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((h as u32) % (env.fix::<i32>(this_ + 4) as u32));
    __pc = 0;
    }
    2 => {
    __pc = if (c != 0) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<i8>(acString);
    c = __t1;
    __pc = 2;
    }
    4 => {
    acString = env.ptr_add(acString, 1);
    __pc = 3;
    }
    5 => {
    let __t2 = ((((h as u32) * (33 as u32)) as u32) + ((c as u32) as u32));
    h = __t2;
    __pc = 4;
    }
    6 => {
    c = env.fix::<i8>(acString);
    __pc = 2;
    }
    7 => {
    h = (0 as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}
