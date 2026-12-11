pub fn g00b5a9d0_m_SetTripleInts_0(env: &mut Env, this_: u32, aiFirst: i32, aiSecond: i32, aiThird: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aiThird;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (264 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = aiSecond;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (260 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = aiFirst;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (256 as i64)) as u32), __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
