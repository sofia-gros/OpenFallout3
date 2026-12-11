pub fn g0076aa70_m_FUN_0076aa70_0(env: &mut Env, this_: u32) -> u16 {
    let mut count: u32 = 0;
    let mut node: u32 = 0;
    let mut value: u16 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = (((value as i32) + (2 as i32)) as u16);
    value = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (((value as i32) * (5 as i32)) as u16);
    value = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = ((value as u16) + ((count as u16) as u16));
    value = __t3;
    __pc = 3;
    }
    5 => {
    value = ((if (env.fix::<i32>((env.ptr_add((this_ as u32), (12 as i64)) as u32)) != 0) { env.g::<i32>(5) } else { 0 }) as u16);
    __pc = 4;
    }
    6 => {
    __pc = if (node != PTR_NULL) { 9 } else { 5 };
    }
    7 => {
    let __t4 = env.fix::<u32>((env.ptr_add((node as u32), (4 as i64)) as u32));
    node = __t4;
    __pc = 6;
    }
    8 => {
    count = ((count) + 1);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i32>((env.ptr_add((node as u32), (0 as i64)) as u32)) as i32) != (0 as i32)) { 8 } else { 7 };
    }
    10 => {
    __pc = if (node != PTR_NULL) { 9 } else { 5 };
    }
    11 => {
    node = this_;
    __pc = 10;
    }
    12 => {
    count = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}
