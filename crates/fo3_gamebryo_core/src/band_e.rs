//! Band E drafts. Seams are closures; no values invented.
use crate::band_a::Point3;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct VertexData {
    pub mesh_info: u32,
    pub triangle: u16,
    pub position: Point3,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LinkObj {
    pub previous: Option<usize>,
    pub next: usize,
    pub mesh_info: u32,
    pub triangle: u16,
    pub index: i32,
    pub extra: bool,
    pub active: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ConnObj {
    pub first: usize,
    pub second: usize,
    pub mesh_info: u32,
    pub triangle: u16,
    pub field44: u32,
    pub extra: bool,
    pub first_link: usize,
    pub second_link: usize,
    pub normal_dot: f32,
}

#[derive(Default)]
pub struct PairBuilder {
    pub vertices: Vec<VertexData>,
    pub vertex_conns: Vec<Vec<usize>>,
    pub links: Vec<LinkObj>,
    pub conns: Vec<ConnObj>,
    pub first_vertices: Vec<usize>,
    pub second_vertices: Vec<usize>,
    pub first_links: Vec<usize>,
    pub second_links: Vec<usize>,
    pub connections: Vec<usize>,
}

/// Canon 0x0060bcc0: build a vertex pair plus link pair plus connection
/// from the shared triangle record; the normal dot product keeps canon's
/// operand order (n1.x*n2.x + n2.y*n1.y + n2.z*n1.z).
#[allow(clippy::too_many_arguments)]
pub fn build_pair(
    b: &mut PairBuilder,
    first_point: Point3,
    second_point: Point3,
    shared_triangle: u16,
    shared_field08: u32,
    pair_first_triangle: u16,
    pair_second_triangle: u16,
    create_vertex: &mut dyn FnMut(&mut Vec<VertexData>) -> usize,
    arena_link: &mut dyn FnMut(&mut Vec<LinkObj>) -> usize,
    arena_conn: &mut dyn FnMut(&mut Vec<ConnObj>) -> usize,
    mesh_info: &mut dyn FnMut() -> u32,
    normal: &mut dyn FnMut(bool, u16) -> Point3,
) {
    let first = create_vertex(&mut b.vertices);
    b.vertex_conns.push(Vec::new());
    b.vertices[first].mesh_info = mesh_info();
    b.vertices[first].triangle = shared_triangle;
    b.vertices[first].position = first_point;
    let second = create_vertex(&mut b.vertices);
    b.vertex_conns.push(Vec::new());
    b.vertices[second].mesh_info = mesh_info();
    b.vertices[second].triangle = shared_triangle;
    b.vertices[second].position = second_point;

    let first_link = arena_link(&mut b.links);
    b.links[first_link].previous = b.first_vertices.last().copied();
    b.links[first_link].next = first;
    b.links[first_link].mesh_info = mesh_info();
    b.links[first_link].triangle = shared_triangle;
    b.links[first_link].index = -1;
    b.links[first_link].extra = false;
    b.links[first_link].active = true;

    let second_link = arena_link(&mut b.links);
    b.links[second_link].previous = b.second_vertices.last().copied();
    b.links[second_link].next = second;
    b.links[second_link].mesh_info = mesh_info();
    b.links[second_link].triangle = shared_triangle;
    b.links[second_link].index = -1;
    b.links[second_link].extra = false;
    b.links[second_link].active = true;

    let connection = arena_conn(&mut b.conns);
    b.conns[connection].first = first;
    b.conns[connection].second = second;
    b.conns[connection].mesh_info = mesh_info();
    b.conns[connection].triangle = shared_triangle;
    b.conns[connection].field44 = shared_field08;
    b.conns[connection].extra = false;
    b.conns[connection].first_link = first_link;
    b.conns[connection].second_link = second_link;

    b.vertex_conns[first].push(connection);
    b.vertex_conns[second].push(connection);

    let n1 = normal(true, pair_first_triangle);
    let n2 = normal(false, pair_second_triangle);
    b.conns[connection].normal_dot = n1.x * n2.x + n2.y * n1.y + n2.z * n1.z;

    b.first_vertices.push(first);
    b.second_vertices.push(second);
    b.first_links.push(first_link);
    b.second_links.push(second_link);
    b.connections.push(connection);
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MoveRequest {
    pub location_pos: Point3,
    pub speed: f32,
    pub direction: Point3,
    pub flag9d: bool,
    pub flag9e: bool,
    pub cant_open: bool,
    pub heading: f32,
    pub ready: u8,
}

/// Canon 0x00600aa0: initialise a movement request from an actor, in
/// canon evaluation order.
#[allow(clippy::too_many_arguments)]
pub fn init_move_request(
    req: &mut MoveRequest,
    speed_scale: f64,
    make_location: &mut dyn FnMut() -> Point3,
    copy_location: &mut dyn FnMut(&mut MoveRequest, Point3),
    actor_speed: &mut dyn FnMut() -> f32,
    make_direction: &mut dyn FnMut() -> Point3,
    copy_direction: &mut dyn FnMut(&mut MoveRequest, Point3),
    flag_e0: &mut dyn FnMut() -> bool,
    flag_f0: &mut dyn FnMut() -> bool,
    is_special: &mut dyn FnMut() -> bool,
    cant_open: &mut dyn FnMut() -> bool,
    heading: &mut dyn FnMut(i32) -> f32,
) {
    let location = make_location();
    copy_location(req, location);
    req.speed = (actor_speed() as f64 * speed_scale) as f32;
    let direction = make_direction();
    copy_direction(req, direction);
    req.flag9d = flag_e0();
    req.flag9e = flag_f0();
    if is_special() {
        req.cant_open = cant_open();
    }
    req.heading = heading(0);
    req.ready = 1;
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct DtorState {
    pub primary: Option<usize>,
    pub secondary: Option<usize>,
    pub tertiary: Option<usize>,
    pub resource: Option<usize>,
    pub resource2: Option<usize>,
    pub resource3: Option<usize>,
    pub extra: Option<usize>,
    pub task: Option<usize>,
    pub group: Option<usize>,
    pub group2: Option<usize>,
    pub root_first: usize,
    pub root_renderer: usize,
}

/// Canon 0x00614f90 (destructor): ordered teardown. Note the canon does
/// NOT clear `tertiary`; every other listed field is cleared in order.
#[allow(clippy::too_many_arguments)]
pub fn destroy_owner(
    s: &mut DtorState,
    global_flag: bool,
    manager: Option<usize>,
    registry_remove: &mut dyn FnMut(),
    counter_dec: &mut dyn FnMut(),
    global_release: &mut dyn FnMut(usize),
    task_submit: &mut dyn FnMut(usize, i32),
    manager_attach: &mut dyn FnMut(usize, usize, usize),
    renderer_release: &mut dyn FnMut(usize),
    delete_group: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(Option<usize>),
    flag_active: &mut dyn FnMut() -> bool,
    global_refresh: &mut dyn FnMut(),
) {
    if s.primary.is_some() {
        registry_remove();
    }
    if let Some(primary) = s.primary {
        counter_dec();
        if let Some(resource) = s.resource {
            global_release(resource);
        } else {
            global_release(primary);
        }
    } else if let Some(task) = s.task {
        task_submit(task, 0);
    }
    if global_flag {
        if s.secondary.is_some() && s.group.is_some() {
            let g = s.group.expect("checked");
            if manager.is_some() {
                manager_attach(g, s.root_first, s.root_renderer);
            }
            if let Some(r2) = s.resource2 {
                renderer_release(r2);
            }
            if let Some(g) = s.group.take() {
                delete_group(g);
            }
        }
        if s.tertiary.is_some() && s.group2.is_some() {
            let g = s.group2.expect("checked");
            if manager.is_some() {
                manager_attach(g, s.root_first, s.root_renderer);
            }
            if let Some(r3) = s.resource3 {
                renderer_release(r3);
            }
            if let Some(g) = s.group2.take() {
                delete_group(g);
            }
        }
    }
    release(s.resource);
    release(s.resource2);
    release(s.resource3);
    s.task = None;
    s.primary = None;
    s.secondary = None;
    s.resource = None;
    s.resource2 = None;
    s.resource3 = None;
    s.extra = None;
    if flag_active() {
        global_refresh();
    }
}

