pub fn g005b0070_m_FUN_005b0070_0(env: &mut Env, this_: u32, triangle: i32, base: i32, strip: bool, indices: u32, vertices: u32, remap: u32) -> bool {
    let mut flags: i32 = 0;
    let mut result: bool = false;
    let mut i: i32 = 0;
    let mut inside: i32 = 0;
    let mut vertex: u16 = 0;
    let mut __pc: u32 = 32;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if ((((((flags as i32) & (3 as i32)) as i32) == (3 as i32)) || ((((flags as i32) & (12 as i32)) as i32) == (12 as i32))) && (((flags as i32) & (16 as i32)) != 0)) { 2 } else { 1 };
    }
    4 => {
    i = ((i) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) < (3 as i32)) { 28 } else { 3 };
    }
    6 => {
    return true;
    __pc = 4;
    }
    7 => {
    __pc = if ((inside as i32) == (3 as i32)) { 6 } else { 4 };
    }
    8 => {
    inside = ((inside) + 1);
    __pc = 7;
    }
    9 => {
    let __t2 = ((flags as i32) | (16 as i32));
    flags = __t2;
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>((vertices + ((vertex as u32) * 12)) + 8) as f64) > (0.10000000149011612f64 as f64)) { 9 } else { 7 };
    }
    11 => {
    let __t3 = ((flags as i32) | (4 as i32));
    flags = __t3;
    __pc = 10;
    }
    12 => {
    let __t4 = ((flags as i32) | (8 as i32));
    flags = __t4;
    __pc = 10;
    }
    13 => {
    inside = ((inside) + 1);
    __pc = 10;
    }
    14 => {
    __pc = if ((env.fix::<f32>((vertices + ((vertex as u32) * 12)) + 4) as f64) > (1.0f64 as f64)) { 12 } else { 13 };
    }
    15 => {
    __pc = if ((env.fix::<f32>((vertices + ((vertex as u32) * 12)) + 4) as f64) < (0.0f64 as f64)) { 11 } else { 14 };
    }
    16 => {
    let __t5 = ((flags as i32) | (1 as i32));
    flags = __t5;
    __pc = 15;
    }
    17 => {
    let __t6 = ((flags as i32) | (2 as i32));
    flags = __t6;
    __pc = 15;
    }
    18 => {
    inside = ((inside) + 1);
    __pc = 15;
    }
    19 => {
    __pc = if ((env.fix::<f32>((vertices + ((vertex as u32) * 12)) + 0) as f64) > (1.0f64 as f64)) { 17 } else { 18 };
    }
    20 => {
    __pc = if ((env.fix::<f32>((vertices + ((vertex as u32) * 12)) + 0) as f64) < (0.0f64 as f64)) { 16 } else { 19 };
    }
    21 => {
    let __t7 = env.fix::<u16>(remap + ((vertex as u32) * 2));
    vertex = __t7;
    __pc = 20;
    }
    22 => {
    __pc = if (remap != PTR_NULL) { 21 } else { 20 };
    }
    23 => {
    let __t8 = (((env.fix::<u16>(indices + ((((triangle as i32) + (i as i32)) as u32) * 2)) as i32) + (base as i32)) as u16);
    vertex = __t8;
    __pc = 22;
    }
    24 => {
    let __t9 = (((env.fix::<u16>(indices + ((((((triangle as i32) * (3 as i32)) as i32) + (i as i32)) as u32) * 2)) as i32) + (base as i32)) as u16);
    vertex = __t9;
    __pc = 22;
    }
    25 => {
    __pc = if strip { 23 } else { 24 };
    }
    26 => {
    let __t10 = 0;
    inside = __t10;
    __pc = 25;
    }
    27 => {
    vertex = (0 as u16);
    __pc = 26;
    }
    28 => {
    __pc = 27;
    }
    29 => {
    i = 0;
    __pc = 5;
    }
    30 => {
    let __t11 = 0;
    flags = __t11;
    __pc = 29;
    }
    31 => {
    result = false;
    __pc = 30;
    }
    32 => {
    __pc = 31;
    }
    _ => { break; }
    }
    }
    return false;
}
