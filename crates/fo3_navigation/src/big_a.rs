//! Pathing raycast search build-path draft (canon at 0x00604430).
//! Seams: compute-bounds, init/cleanup raycasts, underwater cast, stepped
//! raycast, and triangle-center lookup are fields supplied by the caller.

use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Point3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Location {
    pub point: Point3,
    /// Seam result of the owning-cell query: water height when a cell exists.
    pub cell_water: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PathItem {
    pub location: Location,
    /// Seam result of the mesh query: triangle center when it succeeds.
    pub mesh_center: Option<Point3>,
}

#[derive(Clone)]
pub struct Request {
    pub e_type: i32,
    pub actor_radius: f32,
    pub goal: Location,
    pub start: Location,
    pub path: Vec<PathItem>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct OutLocation {
    pub location: Location,
    pub flag_set: Option<bool>,
}
impl OutLocation {
    fn new(location: Location) -> Self {
        Self { location, flag_set: None }
    }
}

#[derive(Default)]
pub struct Result {
    pub e_type: i32,
    pub status: i32,
    pub locations: Vec<OutLocation>,
}

pub struct Search {
    pub e_type: i32,
    pub actor_radius: f32,
    pub raycast_count: i32,
    pub bounds_min: Point3,
    pub bounds_max: Point3,
    pub goal_location: Location,
    pub start_location: Location,
    // Seam inputs.
    pub init_ok: bool,
    pub underwater_ok: bool,
    pub raycast_results: VecDeque<bool>,
    // Seam call log, in canon call order.
    pub events: Vec<String>,
}

impl Search {
    pub fn new() -> Self {
        Self {
            e_type: 0,
            actor_radius: 0.0,
            raycast_count: 0,
            bounds_min: Point3::default(),
            bounds_max: Point3::default(),
            goal_location: Location { point: Point3::default(), cell_water: None },
            start_location: Location { point: Point3::default(), cell_water: None },
            init_ok: true,
            underwater_ok: false,
            raycast_results: VecDeque::new(),
            events: Vec::new(),
        }
    }
    fn compute_bounds(&mut self, _path: &[PathItem]) {
        self.events.push("compute_bounds".into());
    }
    fn init_raycasts(&mut self) -> bool {
        self.events.push("init".into());
        self.init_ok
    }
    fn cleanup_raycasts(&mut self) {
        self.events.push("cleanup".into());
    }
    fn underwater(&mut self, _a: Point3, _b: Point3) -> bool {
        self.events.push("underwater".into());
        self.underwater_ok
    }
    fn raycast_steps(&mut self, _a: Point3, _b: Point3) -> bool {
        self.events.push("raycast".into());
        self.raycast_results.pop_front().unwrap_or(false)
    }

    pub fn build_path(&mut self, request: &mut Request, result: &mut Result) -> i32 {
        self.e_type = request.e_type;
        result.e_type = self.e_type;
        self.actor_radius = if request.actor_radius > 32.0 { request.actor_radius } else { 32.0 };
        self.raycast_count = 0;

        match request.e_type {
            1 | 0 => {
                self.goal_location = request.goal;
                let path = std::mem::take(&mut request.path);
                self.compute_bounds(&path);
                request.path = path;
            }
            2 => {
                self.goal_location = request.goal;
                self.start_location = request.start;
                let delta = self.goal_location.point.sub(self.start_location.point);
                let fmax = if delta.x.abs() > delta.y.abs() { delta.x.abs() } else { delta.y.abs() };
                let fzmin = if self.start_location.point.z < self.goal_location.point.z {
                    self.start_location.point.z
                } else {
                    self.goal_location.point.z
                };
                let fzmax = if self.start_location.point.z > self.goal_location.point.z {
                    self.start_location.point.z
                } else {
                    self.goal_location.point.z
                };
                let center = self.goal_location.point.add(self.start_location.point).scale(0.5);
                self.bounds_min = center.sub(Point3::new(fmax * 0.5, fmax * 0.5, 0.0));
                self.bounds_max = center.add(Point3::new(fmax * 0.5, fmax * 0.5, 0.0));
                self.bounds_min.z = fzmin;
                self.bounds_max.z = fzmax;

                if !self.init_raycasts() {
                    result.status = 2;
                    return 2;
                }
                let s = self.start_location;
                let g = self.goal_location;
                let both_under = s.cell_water.is_some()
                    && g.cell_water.is_some()
                    && s.point.z < s.cell_water.unwrap()
                    && g.point.z < g.cell_water.unwrap();
                let passed = if both_under {
                    self.underwater(s.point, g.point)
                } else {
                    self.raycast_steps(s.point, g.point)
                };
                if passed {
                    result.locations.push(OutLocation::new(request.start));
                    result.locations.push(OutLocation::new(request.goal));
                    result.status = 1;
                } else {
                    result.status = 2;
                }
                self.cleanup_raycasts();
                return result.status;
            }
            _ => {}
        }

        if !self.init_raycasts() {
            return 2;
        }
        // Canon loop has no increment of raycast_count in its body.
        self.raycast_count = 0;
        while self.raycast_count < 10 && !request.path.is_empty() {
            let front = request.path[0];
            let passed = if self.e_type == 0 {
                self.raycast_steps(self.goal_location.point, front.location.point)
            } else {
                self.raycast_steps(front.location.point, self.goal_location.point)
            };
            if passed {
                let edge = front;
                if let Some(center) = edge.mesh_center {
                    let mut point_on_edge = edge.location.point;
                    point_on_edge = point_on_edge.add(center.sub(point_on_edge).scale(0.1));
                    result.locations.push(OutLocation::new(self.goal_location));
                    result.locations.push(OutLocation::new(Location {
                        point: point_on_edge,
                        cell_water: edge.location.cell_water,
                    }));
                    if let Some(last) = result.locations.last_mut() {
                        last.flag_set = Some(false);
                    }
                    result.status = 1;
                    break;
                } else {
                    request.path.clear();
                    self.events.push("path_clear".into());
                    result.status = 2;
                    break;
                }
            } else {
                request.path.remove(0);
                if request.path.is_empty() {
                    result.status = 2;
                    break;
                } else {
                    result.status = 0;
                }
            }
        }
        self.cleanup_raycasts();
        result.status
    }
}
