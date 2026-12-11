pub fn g00cdd3f0_fn_0(env: &mut Env, entries: u32) -> () {
    let mut count: i32 = 0;
    let mut index: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    index = ((index) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((index as i32) < (count as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(env.ptr_add((env.fix::<u32>((env.fix::<i32>((entries + 0) + ((3 as u32) * 4)) as u32) + ((index as u32) * 4)) as u32), (4 as i64)), __t1);
    __pc = 1;
    }
    4 => {
    index = 0;
    __pc = 2;
    }
    5 => {
    count = env.fix::<i32>((entries + 0) + ((4 as u32) * 4));
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
