pub fn g00478ab0_fn_0(env: &mut Env, pHolder: u32, pList: u32) -> () {
    let mut pNode: u32 = 0;
    let mut iValue: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(pList + 12);
    env.set_fix::<i32>(pList + 12, ((__t1) + 1));
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(pList + 12);
    env.set_fix::<i32>(pList + 20, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((iValue as i32) == (env.fix::<i32>(pList + 16) as i32)) { 2 } else { 1 };
    }
    4 => {
    return;
    __pc = 3;
    }
    5 => {
    __pc = if (!(iValue != 0)) { 4 } else { 3 };
    }
    6 => {
    iValue = env.fix::<i32>(pNode + 8);
    __pc = 5;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if (!(pNode != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    pNode = env.fix::<u32>((env.ptr_add((pHolder as u32), (16 as i64)) as u32));
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
