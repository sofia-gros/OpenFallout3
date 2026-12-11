pub fn g00e11dc0_m_FUN_00e11dc0_0(env: &mut Env, this_: u32) -> () {
    let mut node: i32 = 0;
    let mut cur: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (node != 0) { 6 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<i32>(cur);
    node = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((env.fix::<i32>((env.ptr_add((cur as u32), (48 as i64)) as u32)) as i32) | (1056964608 as i32));
    env.set_fix::<i32>((env.ptr_add((env.fix::<i32>((env.ptr_add((cur as u32), (16 as i64)) as u32)) as u32), (28 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = ((env.fix::<i32>((env.ptr_add((cur as u32), (48 as i64)) as u32)) as i32) | (1056964608 as i32));
    env.set_fix::<i32>((env.ptr_add((env.fix::<i32>((env.ptr_add((cur as u32), (12 as i64)) as u32)) as u32), (28 as i64)) as u32), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = ((env.fix::<i32>((env.ptr_add((cur as u32), (48 as i64)) as u32)) as i32) | (1056964608 as i32));
    env.set_fix::<i32>((env.ptr_add((env.fix::<i32>((env.ptr_add((cur as u32), (8 as i64)) as u32)) as u32), (28 as i64)) as u32), __t4);
    __pc = 4;
    }
    6 => {
    cur = (node as u32);
    __pc = 5;
    }
    7 => {
    return;
    __pc = 1;
    }
    8 => {
    __pc = if (!(node != 0)) { 7 } else { 1 };
    }
    9 => {
    node = env.fix::<i32>(this_ + 44);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
