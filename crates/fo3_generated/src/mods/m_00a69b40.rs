pub fn g00a69b40_m_FUN_00a69b40_0(env: &mut Env, this_: u32, param_2: i32) -> () {
    let mut found: bool = false;
    let mut count: u32 = 0;
    let mut index: u32 = 0;
    let mut value: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>((env.ptr_add((this_ as u32), (24 as i64)) as u32)) as i32) | (1 as i32)) as u16);
    env.set_fix::<u16>((env.ptr_add((this_ as u32), (24 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u16>((env.ptr_add((this_ as u32), (24 as i64)) as u32)) as i32) & (65534 as i32)) as u16);
    env.set_fix::<u16>((env.ptr_add((this_ as u32), (24 as i64)) as u32), __t2);
    __pc = 0;
    }
    3 => {
    __pc = if found { 1 } else { 2 };
    }
    4 => {
    __pc = if ((index as u32) < (count as u32)) { 9 } else { 3 };
    }
    5 => {
    index = ((index) + 1);
    __pc = 4;
    }
    6 => {
    value = env.ptr_add(value, 4);
    __pc = 5;
    }
    7 => {
    __pc = 3;
    }
    8 => {
    let __t3 = true;
    found = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i32>(value) as i32) != (0 as i32)) { 8 } else { 6 };
    }
    10 => {
    value = env.ptr_add(env.fix::<u32>((env.ptr_add((this_ as u32), (32 as i64)) as u32)), (((1 as i64)) * 4));
    __pc = 9;
    }
    11 => {
    __pc = if ((index as u32) < (count as u32)) { 10 } else { 3 };
    }
    12 => {
    index = (1 as u32);
    __pc = 11;
    }
    13 => {
    count = (env.fix::<u16>((env.ptr_add((this_ as u32), (38 as i64)) as u32)) as u32);
    __pc = 12;
    }
    14 => {
    __pc = if (!found) { 13 } else { 3 };
    }
    15 => {
    found = ((param_2 as i32) != (0 as i32));
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
