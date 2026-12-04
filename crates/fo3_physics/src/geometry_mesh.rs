//! Geometry-processing mesh operations: triangle validation and plane
//! construction, packed-link triangle topology editing (edge flip, edge
//! removal, edge-pair unbinding), convex-hull helper queries and vertex
//! gathering.
//!
//! The topology model mirrors the original packed edge representation: a
//! link word carries an edge index in its low two bits and identifies the
//! linked triangle in the remaining bits, so a link whose triangle bits
//! are zero is the null edge. In this port the triangle is identified by
//! `(slot + 1)` in those bits, which preserves the null test exactly.

/// Four-component vector used by the geometry-processing routines.
pub type Vec4 = [f32; 4];

fn sub4(a: &Vec4, b: &Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn length_squared3(v: &Vec4) -> f32 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn length3(v: &Vec4) -> f32 {
    length_squared3(v).sqrt()
}

fn dot3(a: &Vec4, b: &Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: &Vec4, b: &Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        a[3],
    ]
}

/// A mesh vertex whose contact position sits after four leading words in
/// the original record layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactVertex {
    pub leading_words: [u32; 4],
    pub position: Vec4,
}

/// Validates triangles against minimum edge-length and area thresholds
/// and builds their planes. A failed check raises the degenerate flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct TriangleChecker {
    pub min_edge_length_squared: f32,
    pub min_triangle_area_squared: f32,
    pub degenerate: bool,
}

impl TriangleChecker {
    /// Checks the three edges of triangle `a`/`b`/`c` and writes the
    /// normalized plane into `plane_out`: xyz is the unit normal and w is
    /// the negative dot of the normal with `a`. When `report` is set, an
    /// edge whose squared length is at or below the edge tolerance, or a
    /// plane whose length is below the area threshold, marks the checker
    /// degenerate and makes the result false. The plane is produced
    /// either way.
    pub fn check_triangle(
        &mut self,
        a: &Vec4,
        b: &Vec4,
        c: &Vec4,
        plane_out: &mut Vec4,
        report: bool,
    ) -> bool {
        let tolerance = self.min_edge_length_squared;
        let mut ok = true;

        let ab = sub4(b, a);
        if report && length_squared3(&ab) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        let ac = sub4(c, a);
        if report && length_squared3(&ac) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        let cb = sub4(c, b);
        if report && length_squared3(&cb) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        *plane_out = cross(&ab, &ac);
        let len = length3(plane_out);
        plane_out[3] = len;
        if report && len < self.min_triangle_area_squared {
            self.degenerate = true;
            ok = false;
        }

        let scale = 1.0 / plane_out[3];
        for component in plane_out.iter_mut() {
            *component *= scale;
        }
        plane_out[3] = -dot3(plane_out, a);
        ok
    }

    /// Runs the triangle check over the data blocks of three input
    /// records, in first/second/third order.
    pub fn check_triangle_from_blocks(
        &mut self,
        first: &Vec4,
        second: &Vec4,
        third: &Vec4,
        plane_out: &mut Vec4,
        report: bool,
    ) -> bool {
        self.check_triangle(first, second, third, plane_out, report)
    }

    /// Computes the hit normal for a triangle given by three contact
    /// vertices: on a successful check the plane is stored as the hit
    /// normal and the result is true.
    pub fn compute_hit_normal(
        &mut self,
        vertex_a: &ContactVertex,
        vertex_b: &ContactVertex,
        vertex_c: &ContactVertex,
        hit_normal: &mut Vec4,
    ) -> bool {
        let mut plane: Vec4 = [0.0; 4];
        if self.check_triangle(
            &vertex_a.position,
            &vertex_b.position,
            &vertex_c.position,
            &mut plane,
            true,
        ) {
            *hit_normal = plane;
            return true;
        }
        false
    }
}

/// Returns true when any of the triangle's three vertices has a contact
/// position exactly equal to `point` in its first three components.
pub fn triangle_has_vertex_at_point(vertices: &[ContactVertex; 3], point: &[f32; 3]) -> bool {
    for vertex in vertices.iter() {
        let p = &vertex.position;
        if p[0] == point[0] && p[1] == point[1] && p[2] == point[2] {
            return true;
        }
    }
    false
}

/// One node of a singly linked value list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValueNode {
    pub primary_value: i32,
    pub secondary_value: i32,
    pub next: Option<usize>,
}

/// When both owner guards hold, walks the value list from `head` and
/// copies every node's secondary value over its primary value.
pub fn copy_secondary_values_to_primary(
    nodes: &mut [ValueNode],
    head: Option<usize>,
    owner_has_primary_data: bool,
    owner_has_list: bool,
) {
    if owner_has_primary_data && owner_has_list {
        let mut current = head;
        while let Some(index) = current {
            nodes[index].primary_value = nodes[index].secondary_value;
            current = nodes[index].next;
        }
    }
}

/// A triangle described by three vertex indices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexTriangle {
    pub vertices: [u32; 3],
}

/// A reference to one directed edge of one triangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceEdge {
    pub face: usize,
    pub edge_index: usize,
}

/// Finds the directed edge from `vertex_a` to `vertex_b`: faces are
/// scanned in list order and, inside each face, the edge whose start
/// vertex (scanning with the previous index starting at 2) is `vertex_a`
/// and whose end vertex is `vertex_b`. Returns the null edge (None)
/// when no face matches.
pub fn find_edge(faces: &[IndexTriangle], vertex_a: u32, vertex_b: u32) -> Option<FaceEdge> {
    for (face_index, face) in faces.iter().enumerate() {
        let mut prev = 2usize;
        for i in 0..3 {
            if face.vertices[prev] == vertex_a && face.vertices[i] == vertex_b {
                return Some(FaceEdge {
                    face: face_index,
                    edge_index: prev,
                });
            }
            prev = i;
        }
    }
    None
}

/// Appends room for `strided_vertex_count` positions to `out` and fills
/// it with the contact positions of the linked vertices in list order,
/// returning the strided vertex count.
pub fn gather_vertex_positions(
    vertices: &[ContactVertex],
    strided_vertex_count: i32,
    out: &mut Vec<Vec4>,
) -> i32 {
    let start = out.len();
    out.resize(start + strided_vertex_count.max(0) as usize, [0.0; 4]);
    for (offset, vertex) in vertices.iter().enumerate() {
        if start + offset < out.len() {
            out[start + offset] = vertex.position;
        }
    }
    strided_vertex_count
}

/// Returns false as soon as any triangle has an edge-flag word with no
/// bits outside its low two bits; true when every flag word of every
/// triangle carries such a bit.
pub fn all_triangle_edge_flags_marked(triangles: &[[u32; 3]]) -> bool {
    for triangle in triangles {
        for flag in triangle.iter() {
            if (flag & 0xffff_fffc) == 0 {
                return false;
            }
        }
    }
    true
}

/// Scales every vertex position component-wise by `scale`, then runs the
/// face update and the statistics update, in that order.
pub fn scale_hull_vertices(
    vertices: &mut [ContactVertex],
    scale: &Vec4,
    update_faces: &mut dyn FnMut(),
    update_statistics: &mut dyn FnMut(),
) {
    for vertex in vertices.iter_mut() {
        for i in 0..4 {
            vertex.position[i] *= scale[i];
        }
    }
    update_faces();
    update_statistics();
}

/// One triangle in a packed-link mesh: three vertex ids, three packed
/// link words, and doubly-linked list membership.
#[derive(Clone, Copy, Debug)]
pub struct LinkedTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub list_previous: Option<usize>,
    pub list_next: Option<usize>,
}

impl Default for LinkedTriangle {
    fn default() -> Self {
        LinkedTriangle {
            vertices: [0; 3],
            links: [0; 3],
            list_previous: None,
            list_next: None,
        }
    }
}

/// One directed edge of a [`LinkedTriangle`], identified by triangle slot
/// and edge index. A default edge is the null edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshEdge {
    pub triangle: Option<usize>,
    pub index: usize,
}

impl MeshEdge {
    pub fn new(triangle: usize, index: usize) -> MeshEdge {
        MeshEdge {
            triangle: Some(triangle),
            index,
        }
    }

    pub fn null() -> MeshEdge {
        MeshEdge::default()
    }

    pub fn is_valid(&self) -> bool {
        self.triangle.is_some()
    }

    /// Packs this edge into a link word: edge index in the low two bits,
    /// triangle identity in the remaining bits.
    pub fn packed(&self) -> u32 {
        match self.triangle {
            Some(slot) => (((slot as u32) + 1) << 2) | (self.index as u32 & 3),
            None => self.index as u32 & 3,
        }
    }

    /// Unpacks a link word into an edge.
    pub fn from_packed(link: u32) -> MeshEdge {
        let index = (link & 3) as usize;
        if (link & !3u32) == 0 {
            MeshEdge {
                triangle: None,
                index,
            }
        } else {
            MeshEdge {
                triangle: Some(((link >> 2) - 1) as usize),
                index,
            }
        }
    }

    pub fn next(&self) -> MeshEdge {
        MeshEdge {
            triangle: self.triangle,
            index: (9 >> (2 * self.index)) & 3,
        }
    }

    pub fn prev(&self) -> MeshEdge {
        MeshEdge {
            triangle: self.triangle,
            index: (0x12 >> (2 * self.index)) & 3,
        }
    }
}

/// A packed-link triangle mesh with a doubly-linked face list.
#[derive(Clone, Debug, Default)]
pub struct LinkedMesh {
    pub triangles: Vec<LinkedTriangle>,
    pub face_head: Option<usize>,
    pub face_tail: Option<usize>,
    pub face_count: usize,
}

impl LinkedMesh {
    /// Adds a triangle at the tail of the face list and returns its slot.
    pub fn add_triangle(&mut self, vertices: [usize; 3]) -> usize {
        let slot = self.triangles.len();
        let previous = self.face_tail;
        self.triangles.push(LinkedTriangle {
            vertices,
            links: [0; 3],
            list_previous: previous,
            list_next: None,
        });
        if let Some(previous) = previous {
            self.triangles[previous].list_next = Some(slot);
        } else {
            self.face_head = Some(slot);
        }
        self.face_tail = Some(slot);
        self.face_count += 1;
        slot
    }

    /// The edge linked from `edge`, decoded from its packed link word.
    pub fn edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.triangles[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    /// The vertex id at the start of `edge`.
    pub fn edge_start(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    fn set_edge_start(&mut self, edge: MeshEdge, vertex: usize) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].vertices[edge.index] = vertex;
    }

    /// The vertex id at the apex of `edge`: the start of its previous
    /// edge.
    pub fn edge_apex(&self, edge: MeshEdge) -> usize {
        self.edge_start(edge.prev())
    }

    /// Binds `edge` to `other`: stores `other` in `edge`'s link slot and,
    /// when `other` is valid, stores `edge` in `other`'s link slot.
    pub fn bind_edge(&mut self, edge: MeshEdge, other: MeshEdge) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].links[edge.index] = other.packed();
        if let Some(other_slot) = other.triangle {
            self.triangles[other_slot].links[other.index] = edge.packed();
        }
    }

    /// Binds two edges through the shared helper: when `b` is valid the
    /// pair is swapped first, then a valid `a` is bound to `b`.
    pub fn bind_edge_pair(&mut self, a: MeshEdge, b: MeshEdge) {
        let (mut a, mut b) = (a, b);
        if b.is_valid() {
            std::mem::swap(&mut a, &mut b);
        }
        if a.is_valid() {
            self.bind_edge(a, b);
        }
    }

    fn remove_from_face_list(&mut self, slot: usize) {
        let next = self.triangles[slot].list_next;
        let previous = self.triangles[slot].list_previous;
        if let Some(next) = next {
            self.triangles[next].list_previous = previous;
        }
        if let Some(previous) = previous {
            self.triangles[previous].list_next = next;
        } else {
            self.face_head = next;
        }
        if self.face_tail == Some(slot) {
            self.face_tail = previous;
        }
        self.face_count -= 1;
    }

    /// Flips `edge` against its linked neighbour: the two triangles swap
    /// apex vertices into each other's start slots and every surrounding
    /// link is rebound, in the original order. Returns the previous edge
    /// of `edge`, or the null edge when `edge` has no linked neighbour.
    pub fn flip_edge(&mut self, edge: MeshEdge) -> MeshEdge {
        let link = self.edge_link(edge);
        if link.is_valid() {
            let next_link = self.edge_link(edge.next());
            let prev_link = self.edge_link(edge.prev());
            let linked_next_link = self.edge_link(link.next());
            let linked_prev_link = self.edge_link(link.prev());
            let link_apex = self.edge_apex(link);
            self.set_edge_start(edge, link_apex);
            let edge_apex = self.edge_apex(edge);
            self.set_edge_start(link, edge_apex);
            self.bind_edge(edge.prev(), link.prev());
            self.bind_edge(edge.next(), next_link);
            self.bind_edge(edge, linked_prev_link);
            self.bind_edge(link.next(), linked_next_link);
            self.bind_edge(link, prev_link);
            return edge.prev();
        }
        MeshEdge::null()
    }

    /// Unbinds the edge pair `a`/`b`: for three steps, each edge's linked
    /// neighbours are rebound to each other when they belong to a
    /// different triangle than the opposite edge, then both edges are
    /// bound to the null edge and the walk advances (`a` to its next
    /// edge, `b` to its previous edge). Afterwards both triangles are
    /// removed from the face list. Always returns true.
    pub fn unbind_edge_pair(&mut self, a: MeshEdge, b: MeshEdge) -> bool {
        let saved_first = a.triangle;
        let saved_second = b.triangle;
        let (mut a, mut b) = (a, b);
        for _ in 0..3 {
            if a.triangle != self.edge_link(b).triangle {
                let mut c = self.edge_link(a);
                let mut d = self.edge_link(b);
                if d.is_valid() {
                    std::mem::swap(&mut c, &mut d);
                }
                if c.is_valid() {
                    self.bind_edge(c, d);
                }
            }
            self.bind_edge(b, MeshEdge::null());
            self.bind_edge(a, MeshEdge::null());
            a = a.next();
            b = b.prev();
        }
        if let Some(slot) = saved_first {
            self.remove_from_face_list(slot);
        }
        if let Some(slot) = saved_second {
            self.remove_from_face_list(slot);
        }
        true
    }

    /// Removes `edge` and its linked opposite from the mesh. The fan of
    /// triangles around the edge's end vertex is first re-pointed at the
    /// anchor vertex (the start of the edge's next edge), notifying each
    /// visited triangle when `notify` is set; then the neighbouring
    /// links on both sides are rebound to each other, the opposite
    /// triangle is unlinked and removed from the face list, and finally
    /// the edge's own triangle is removed from the face list.
    pub fn remove_edge(&mut self, edge: MeshEdge, notify: bool, on_triangle: &mut dyn FnMut(usize)) {
        let anchor_triangle = edge.triangle.unwrap();
        let anchor_index = edge.index;
        let anchor_vertex = self.triangles[anchor_triangle].vertices[(9 >> (2 * anchor_index)) & 3];

        let mut cursor = edge;
        loop {
            self.set_edge_start(cursor, anchor_vertex);
            if notify {
                on_triangle(cursor.triangle.unwrap());
            }
            cursor = self.edge_link(cursor.prev());
            if !(cursor.is_valid() && cursor != MeshEdge::new(anchor_triangle, anchor_index)) {
                break;
            }
        }
        if !cursor.is_valid() {
            cursor = MeshEdge::from_packed(self.triangles[anchor_triangle].links[anchor_index]).next();
            while cursor.is_valid() {
                self.set_edge_start(cursor, anchor_vertex);
                if notify {
                    on_triangle(cursor.triangle.unwrap());
                }
                cursor = self.edge_link(cursor).next();
            }
        }

        let opposite = self.edge_link(edge);
        if opposite.is_valid() {
            let mut a = self.edge_link(opposite.next());
            let mut b = self.edge_link(opposite.prev());
            if b.is_valid() {
                std::mem::swap(&mut a, &mut b);
            }
            if a.is_valid() {
                self.bind_edge(a, b);
                self.bind_edge(opposite.next(), MeshEdge::null());
                self.bind_edge(opposite.prev(), MeshEdge::null());
            }
            let opposite_slot = opposite.triangle.unwrap();
            let packed_link = self.triangles[opposite_slot].links[opposite.index];
            if (packed_link & !3u32) != 0 {
                let linked = MeshEdge::from_packed(packed_link);
                let linked_slot = linked.triangle.unwrap();
                self.triangles[linked_slot].links[linked.index] = 0;
            }
            self.triangles[opposite_slot].links[opposite.index] = 0;
            self.remove_from_face_list(opposite_slot);
        }

        let mut a = self.edge_link(edge.next());
        let mut b = self.edge_link(edge.prev());
        if b.is_valid() {
            std::mem::swap(&mut a, &mut b);
        }
        if a.is_valid() {
            self.bind_edge(a, b);
            self.bind_edge(edge.next(), MeshEdge::null());
            self.bind_edge(edge.prev(), MeshEdge::null());
        }
        self.remove_from_face_list(anchor_triangle);
    }

    /// Unlinks one packed link word: when the word names a triangle, that
    /// triangle's corresponding link slot is cleared; the word itself is
    /// then cleared.
    fn unlink_link(&mut self, owner: usize, index: usize) {
        let link = self.triangles[owner].links[index];
        if (link & !3u32) != 0 {
            let target = MeshEdge::from_packed(link);
            let target_slot = target.triangle.unwrap();
            self.triangles[target_slot].links[target.index] = 0;
        }
        self.triangles[owner].links[index] = 0;
    }

    /// Removes a hull triangle: unlinks its three edge links, then
    /// removes it from the face list.
    pub fn remove_hull_triangle(&mut self, slot: usize) {
        for i in 0..3 {
            self.unlink_link(slot, i);
        }
        self.remove_from_face_list(slot);
    }
}

/// A hull triangle built from three vertices: the vertex positions, three
/// zeroed link slots, the computed plane, and a marker word set to -1.
#[derive(Clone, Copy, Debug)]
pub struct HullTriangle {
    pub vertex_positions: [Vec4; 3],
    pub link_slots: [i32; 3],
    pub plane: Vec4,
    pub marker: i32,
}

/// Creates a hull triangle from three vertices: link slots start zeroed,
/// the marker starts at -1, and the plane is computed with the triangle
/// checker with reporting enabled.
pub fn create_hull_triangle(
    checker: &mut TriangleChecker,
    vertex_a: &Vec4,
    vertex_b: &Vec4,
    vertex_c: &Vec4,
) -> HullTriangle {
    let mut triangle = HullTriangle {
        vertex_positions: [*vertex_a, *vertex_b, *vertex_c],
        link_slots: [0; 3],
        plane: [0.0; 4],
        marker: -1,
    };
    checker.check_triangle(vertex_a, vertex_b, vertex_c, &mut triangle.plane, true);
    triangle
}

/// Returns the stored vector (`first` or `second`) whose dot product
/// with `direction` is larger; ties return `second`.
pub fn select_larger_dot_vector(first: &Vec4, second: &Vec4, direction: &Vec4) -> Vec4 {
    let dot_first = dot3(direction, first);
    let dot_second = dot3(second, direction);
    if dot_first > dot_second {
        *first
    } else {
        *second
    }
}

/// Selects the vertex of a triple whose position has the largest dot
/// product with `direction` and writes it to the output: xyz is the
/// chosen position and the w component's bits are `0x3f000000` combined
/// with the selected index (0, 1 or 2).
pub fn select_dominant_vertex(positions: &[Vec4; 3], direction: &Vec4) -> Vec4 {
    let score_first = dot3(&positions[0], direction);
    let score_second = dot3(&positions[1], direction);
    let score_third = dot3(&positions[2], direction);

    let selected: usize = if score_first > score_second {
        if score_first > score_third {
            0
        } else {
            2
        }
    } else if score_second > score_third {
        1
    } else {
        2
    };

    let mut output = positions[selected];
    output[3] = f32::from_bits(0x3f00_0000 | selected as u32);
    output
}

/// Tracks the closest point found on any triangle so far.
#[derive(Clone, Copy, Debug)]
pub struct ClosestPointCollector {
    pub point: Vec4,
    pub best_distance: f32,
    pub closest_point: Vec4,
    pub closest_weights: Vec4,
    pub best_triangle: Option<usize>,
}

/// Evaluates one triangle through the closest-point routine and, when
/// its distance beats the stored best, records the distance, the closest
/// point, the barycentric weights and the triangle. Returns the stored
/// best distance.
pub fn update_closest_point(
    collector: &mut ClosestPointCollector,
    triangle: usize,
    vertex_a: &Vec4,
    vertex_b: &Vec4,
    vertex_c: &Vec4,
    closest_point_on_triangle: impl Fn(&Vec4, &Vec4, &Vec4, &Vec4) -> (f32, Vec4, Vec4),
) -> f32 {
    let (distance, closest, weights) =
        closest_point_on_triangle(&collector.point, vertex_a, vertex_b, vertex_c);
    if distance < collector.best_distance {
        collector.best_distance = distance;
        collector.closest_point = closest;
        collector.closest_weights = weights;
        collector.best_triangle = Some(triangle);
    }
    collector.best_distance
}
