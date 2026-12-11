pub fn g00a5f7b0_fn_0(env: &mut Env, pNode: i32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>((((pNode as i32) + (44 as i32)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = pNode;
    env.set_g::<i32>(22, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.g::<i32>(22);
    env.set_fix::<i32>((((pNode as i32) + (40 as i32)) as u32), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = pNode;
    env.set_fix::<i32>((((env.g::<i32>(22) as i32) + (44 as i32)) as u32), __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>((((pNode as i32) + (40 as i32)) as u32), __t5);
    __pc = 3;
    }
    7 => {
    __pc = if ((env.g::<i32>(22) as i32) != (0 as i32)) { 5 } else { 6 };
    }
    8 => {
    let __t6 = pNode;
    env.set_g::<i32>(21, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.g::<i32>(21) as i32) == (0 as i32)) { 8 } else { 7 };
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
