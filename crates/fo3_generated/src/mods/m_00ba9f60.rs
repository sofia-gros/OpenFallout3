pub fn g00ba9f60_m_FUN_00ba9f60_0(env: &mut Env, this_: u32, out: u32, afValue: f32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_div(env.x87_sub((afValue as f64), (env.fix::<f32>((env.fix::<u32>(this_ + 24) + ((env.fix::<i32>(out + 0) as u32) * 72)) + 64) as f64)), env.x87_sub((env.fix::<f32>((env.fix::<u32>(this_ + 24) + ((((env.fix::<i32>(out + 0) as i32) + (1 as i32)) as u32) * 72)) + 64) as f64), (env.fix::<f32>((env.fix::<u32>(this_ + 24) + ((env.fix::<i32>(out + 0) as u32) * 72)) + 64) as f64))) as f32);
    env.set_fix::<f32>(out + 4, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 28) as i32)) { 6 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = ((i as i32) - (1 as i32));
    env.set_fix::<i32>(out + 0, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if ((afValue as f64) < (env.fix::<f32>((env.fix::<u32>(this_ + 24) + ((i as u32) * 72)) + 64) as f64)) { 5 } else { 2 };
    }
    7 => {
    i = 1;
    __pc = 3;
    }
    8 => {
    let __t3 = 0;
    env.set_fix::<i32>(out + 0, __t3);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u32>(this_ + 24) != 0) && ((env.fix::<i32>(this_ + 28) as i32) >= (2 as i32))) { 8 } else { 0 };
    }
    _ => { break; }
    }
    }
}
