pub fn g009dc810_m_FUN_009dc810_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((env.ptr_add((this_ as u32), (76 as i64)) as u32));
    env.set_fix::<f32>((out + ((11 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>((env.ptr_add((this_ as u32), (72 as i64)) as u32));
    env.set_fix::<f32>((out + ((10 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>((env.ptr_add((this_ as u32), (68 as i64)) as u32));
    env.set_fix::<f32>((out + ((9 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>((env.ptr_add((this_ as u32), (64 as i64)) as u32));
    env.set_fix::<f32>((out + ((8 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>((env.ptr_add((this_ as u32), (60 as i64)) as u32));
    env.set_fix::<f32>((out + ((7 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>((env.ptr_add((this_ as u32), (56 as i64)) as u32));
    env.set_fix::<f32>((out + ((6 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>((env.ptr_add((this_ as u32), (52 as i64)) as u32));
    env.set_fix::<f32>((out + ((5 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>((env.ptr_add((this_ as u32), (48 as i64)) as u32));
    env.set_fix::<f32>((out + ((4 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    env.set_fix::<f32>((out + ((3 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>((env.ptr_add((this_ as u32), (40 as i64)) as u32));
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>((env.ptr_add((this_ as u32), (36 as i64)) as u32));
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>((env.ptr_add((this_ as u32), (32 as i64)) as u32));
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
