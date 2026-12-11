pub fn g00a893b0_m_SetValues_0(env: &mut Env, this_: u32, aiValue0: i32, aiValue1: i32, aiValue2: i32, aiValue3: i32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aiValue3;
    env.set_fix::<i32>((env.ptr_add(this_, (24 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = aiValue2;
    env.set_fix::<i32>((env.ptr_add(this_, (20 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = aiValue1;
    env.set_fix::<i32>((env.ptr_add(this_, (16 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = aiValue0;
    env.set_fix::<i32>((env.ptr_add(this_, (12 as i64)) as u32), __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
