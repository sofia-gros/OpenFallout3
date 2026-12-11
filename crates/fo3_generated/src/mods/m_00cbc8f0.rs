pub fn g00cbc8f0_m_FUN_00cbc8f0_0(env: &mut Env, this_: u32, aiValue: i32) -> () {
    let mut count: i32 = 0;
    let mut data: u32 = 0;
    let mut val: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((count as i32) >= (0 as i32)) { 5 } else { 0 };
    }
    2 => {
    count = ((count) - 1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    __pc = if ((val as i32) == (aiValue as i32)) { 3 } else { 2 };
    }
    5 => {
    let __t1 = (env.fix::<u8>(data + ((count as u32) * 1)) as i32);
    val = __t1;
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    data = (env.fix::<i32>((env.ptr_add((this_ as u32), (12 as i64)) as u32)) as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((count as i32) >= (0 as i32)) { 7 } else { 0 };
    }
    9 => {
    count = ((env.fix::<i32>((env.ptr_add((this_ as u32), (16 as i64)) as u32)) as i32) - (1 as i32));
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
