pub fn g009e1520_m_InitChainData_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut zero: i32 = 0;
    let mut iCount: i32 = 0;
    let mut iTripleCount: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = iTripleCount;
    env.set_fix::<i32>((env.ptr_add(out, (12 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = iTripleCount;
    env.set_fix::<i32>((env.ptr_add(out, (8 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((((((((iCount as i32) * (308 as i32)) as i32) + (51 as i32)) as i64) & (4294967280 as i64)) as i64) + (16 as i64)) as i32);
    env.set_fix::<i32>((env.ptr_add(out, (4 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    iTripleCount = ((iCount as i32) * (3 as i32));
    __pc = 3;
    }
    5 => {
    iCount = env.fix::<i32>((env.ptr_add((this_ as u32), (28 as i64)) as u32));
    __pc = 4;
    }
    6 => {
    let __t4 = 12;
    env.set_fix::<i32>((env.ptr_add(out, (20 as i64)) as u32), __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = 16;
    env.set_fix::<i32>((env.ptr_add(out, (4 as i64)) as u32), __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = zero;
    env.set_fix::<i32>((out as u32), __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = zero;
    env.set_fix::<i32>((env.ptr_add(out, (12 as i64)) as u32), __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = zero;
    env.set_fix::<i32>((env.ptr_add(out, (8 as i64)) as u32), __t8);
    __pc = 9;
    }
    11 => {
    zero = 0;
    __pc = 10;
    }
    12 => {
    let __t9 = (env.ptr_add(this_, (12 as i64)) as i32);
    env.set_fix::<i32>((env.ptr_add(out, (16 as i64)) as u32), __t9);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
