pub fn g00d27f70_m_FUN_00d27f70_0(env: &mut Env, this_: u32, indices: u32, numIndices: i32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (numIndices as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (-1);
    env.set_fix::<i32>((env.fix::<u32>(env.fix::<u32>(this_ + 0)) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    let __t3 = numIndices;
    env.set_fix::<i32>(this_ + 4, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = indices;
    env.set_fix::<u32>(this_ + 0, __t4);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
