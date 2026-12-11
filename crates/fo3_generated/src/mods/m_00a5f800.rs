pub fn g00a5f800_fn_0(env: &mut Env, texture: u32) -> () {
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
    let __t1 = env.fix::<u32>(texture + 40);
    env.set_fix::<u32>(env.fix::<u32>(texture + 44) + 40, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(texture + 44) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<u32>(texture + 44);
    env.set_fix::<u32>(env.fix::<u32>(texture + 40) + 44, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(texture + 40) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    let __t3 = (env.fix::<u32>(texture + 40) as i32);
    env.set_g::<i32>(22, __t3);
    __pc = 5;
    }
    7 => {
    __pc = if ((env.g::<i32>(22) as i32) == ((texture as i32) as i32)) { 6 } else { 5 };
    }
    8 => {
    let __t4 = (env.fix::<u32>(texture + 44) as i32);
    env.set_g::<i32>(21, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.g::<i32>(21) as i32) == ((texture as i32) as i32)) { 8 } else { 7 };
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
