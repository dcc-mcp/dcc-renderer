use serde::{Deserialize, Serialize};
use std::ops::{Add, Div, Mul, Neg, Sub};
const PI: f32 = std::f32::consts::PI;
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(transparent)]
pub struct V(pub [f32; 3]);
impl V {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self([x, y, z])
    }
    fn dot(self, b: Self) -> f32 {
        self.0[0] * b.0[0] + self.0[1] * b.0[1] + self.0[2] * b.0[2]
    }
    fn cross(self, b: Self) -> Self {
        Self::new(
            self.0[1] * b.0[2] - self.0[2] * b.0[1],
            self.0[2] * b.0[0] - self.0[0] * b.0[2],
            self.0[0] * b.0[1] - self.0[1] * b.0[0],
        )
    }
    fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    fn unit(self) -> Self {
        self / self.len()
    }
    fn splat(x: f32) -> Self {
        Self([x; 3])
    }
    fn finite(self) -> bool {
        self.0.iter().all(|x| x.is_finite())
    }
    fn valid_color(self) -> bool {
        self.finite() && self.0.iter().all(|x| *x >= 0. && *x <= 1.)
    }
}
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V::new(self.0[0] + b.0[0], self.0[1] + b.0[1], self.0[2] + b.0[2])
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        self + (-b)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, b: f32) -> V {
        V(self.0.map(|x| x * b))
    }
}
impl Mul for V {
    type Output = V;
    fn mul(self, b: V) -> V {
        V::new(self.0[0] * b.0[0], self.0[1] * b.0[1], self.0[2] * b.0[2])
    }
}
impl Div<f32> for V {
    type Output = V;
    fn div(self, b: f32) -> V {
        self * (1. / b)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        self * (-1.)
    }
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub position: V,
    pub target: V,
    pub up: V,
    pub vertical_fov_deg: f32,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Material {
    pub base_color: V,
    pub metallic: f32,
    pub roughness: f32,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Shape {
    Sphere { center: V, radius: f32 },
    Quad { center: V, u: V, v: V },
    Triangle { a: V, b: V, c: V },
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Object {
    pub id: u32,
    pub material: usize,
    pub shape: Shape,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub id: u32,
    pub center: V,
    pub u: V,
    pub v: V,
    pub radiance: V,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Acceleration {
    Bvh,
    BruteForce,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sampling {
    Random,
    Stratified,
    Halton,
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LightSelection {
    #[default]
    Uniform,
    Power,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MicrofacetSampling {
    Ndf,
    Vndf,
}
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Pass {
    Beauty,
    BeautyRgba,
    Alpha,
    Coverage,
    RectangleRadiance,
    EnvironmentRadiance,
    DirectDiffuse,
    IndirectDiffuse,
    DirectSpecular,
    IndirectSpecular,
    Emission,
    Albedo,
    NormalWorld,
    DepthCameraZ,
    ObjectId,
}
impl Pass {
    /// Default 10 passes written when `Job::passes` is omitted (v3 backward compatibility).
    pub const DEFAULT: [Pass; 10] = [
        Self::Beauty,
        Self::BeautyRgba,
        Self::Alpha,
        Self::Coverage,
        Self::RectangleRadiance,
        Self::EnvironmentRadiance,
        Self::Albedo,
        Self::NormalWorld,
        Self::DepthCameraZ,
        Self::ObjectId,
    ];
    /// All 15 native passes supported by the current renderer.
    pub const ALL: [Pass; 15] = [
        Self::Beauty,
        Self::BeautyRgba,
        Self::Alpha,
        Self::Coverage,
        Self::RectangleRadiance,
        Self::EnvironmentRadiance,
        Self::DirectDiffuse,
        Self::IndirectDiffuse,
        Self::DirectSpecular,
        Self::IndirectSpecular,
        Self::Emission,
        Self::Albedo,
        Self::NormalWorld,
        Self::DepthCameraZ,
        Self::ObjectId,
    ];
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Beauty => "beauty",
            Self::BeautyRgba => "beauty_rgba",
            Self::Alpha => "alpha",
            Self::Coverage => "coverage",
            Self::RectangleRadiance => "rectangle_radiance",
            Self::EnvironmentRadiance => "environment_radiance",
            Self::DirectDiffuse => "direct_diffuse",
            Self::IndirectDiffuse => "indirect_diffuse",
            Self::DirectSpecular => "direct_specular",
            Self::IndirectSpecular => "indirect_specular",
            Self::Emission => "emission",
            Self::Albedo => "albedo",
            Self::NormalWorld => "normal_world",
            Self::DepthCameraZ => "depth_camera_z",
            Self::ObjectId => "object_id",
        }
    }
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "beauty" => Ok(Self::Beauty),
            "beauty_rgba" => Ok(Self::BeautyRgba),
            "alpha" => Ok(Self::Alpha),
            "coverage" => Ok(Self::Coverage),
            "rectangle_radiance" => Ok(Self::RectangleRadiance),
            "environment_radiance" => Ok(Self::EnvironmentRadiance),
            "direct_diffuse" => Ok(Self::DirectDiffuse),
            "indirect_diffuse" => Ok(Self::IndirectDiffuse),
            "direct_specular" => Ok(Self::DirectSpecular),
            "indirect_specular" => Ok(Self::IndirectSpecular),
            "emission" => Ok(Self::Emission),
            "albedo" => Ok(Self::Albedo),
            "normal_world" => Ok(Self::NormalWorld),
            "depth_camera_z" => Ok(Self::DepthCameraZ),
            "object_id" => Ok(Self::ObjectId),
            "cryptomatte" | "motion_vectors" | "deep" | "transmission" | "subsurface"
            | "volume" | "shadow_catcher" | "light_groups" => Err(format!(
                "unsupported pass '{name}': not implemented by the current native renderer"
            )),
            _ => Err(format!("unknown pass '{name}'")),
        }
    }
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub schema_version: u32,
    pub max_bounces: u32,
    pub sampling: Sampling,
    pub microfacet_sampling: MicrofacetSampling,
    pub acceleration: Acceleration,
    pub environment: V,
    pub camera: Camera,
    pub width: usize,
    pub height: usize,
    pub samples: u32,
    pub seed: u64,
    pub threads: usize,
    pub materials: Vec<Material>,
    pub objects: Vec<Object>,
    pub light: Light,
    #[serde(default)]
    pub extra_lights: Vec<Light>,
    #[serde(default)]
    pub light_selection: LightSelection,
    pub background: V,
    /// Suppress primary camera misses only; reflection/environment paths are unchanged.
    #[serde(default)]
    pub transparent_background: bool,
    /// Optional subset of native passes to write; omitted writes the default 10 passes.
    #[serde(default)]
    pub passes: Option<Vec<String>>,
}
impl Job {
    fn resolve_passes(&self) -> Result<Vec<Pass>, String> {
        let Some(names) = &self.passes else {
            return Ok(Pass::DEFAULT.to_vec());
        };
        if names.is_empty() {
            return Err("passes must not be empty when specified".into());
        }
        let mut seen = std::collections::HashSet::with_capacity(names.len());
        let mut resolved = Vec::with_capacity(names.len());
        for name in names {
            let pass = Pass::parse(name)?;
            if !seen.insert(pass) {
                return Err(format!("duplicate pass '{name}'"));
            }
            resolved.push(pass);
        }
        Ok(resolved)
    }
    fn validate(&self) -> Result<Vec<Pass>, String> {
        let c = &self.camera;
        if self.schema_version != 3
            || !(1..=12).contains(&self.max_bounces)
            || self.width == 0
            || self.height == 0
            || self.width > 4096
            || self.height > 4096
            || self.samples == 0
            || self.samples > 4096
            || !(1..=4).contains(&self.threads)
        {
            return Err("invalid version, dimensions, sample budget or threads (1..=4)".into());
        }
        if !c.position.finite()
            || !c.target.finite()
            || !c.up.finite()
            || c.vertical_fov_deg <= 0.
            || c.vertical_fov_deg >= 179.
            || !(c.target - c.position).cross(c.up).len().is_finite()
            || (c.target - c.position).cross(c.up).len() < 1e-6
        {
            return Err("invalid camera basis".into());
        }
        if !self.background.finite()
            || self.background.0.iter().any(|x| *x < 0.)
            || !self.environment.finite()
            || self.environment.0.iter().any(|x| *x < 0.)
        {
            return Err("invalid background".into());
        }
        for m in &self.materials {
            if !m.base_color.valid_color()
                || !(0.0..=1.).contains(&m.metallic)
                || !(0.04..=1.).contains(&m.roughness)
            {
                return Err("invalid material".into());
            }
        }
        let mut ids = std::collections::HashSet::new();
        for o in &self.objects {
            if o.id == 0
                || o.id > 16_777_215
                || !ids.insert(o.id)
                || o.material >= self.materials.len()
            {
                return Err("invalid object id or material".into());
            }
            match &o.shape {
                Shape::Sphere { center, radius } => {
                    if !center.finite() || !radius.is_finite() || *radius <= 0. {
                        return Err("invalid sphere".into());
                    }
                }
                Shape::Quad { center, u, v } => {
                    if !valid_quad(*center, *u, *v) {
                        return Err("invalid orthogonal quad".into());
                    }
                }
                Shape::Triangle { a, b, c } => {
                    if !a.finite()
                        || !b.finite()
                        || !c.finite()
                        || (*b - *a).cross(*c - *a).len() < 1e-6
                    {
                        return Err("invalid triangle".into());
                    }
                }
            }
        }
        for l in std::iter::once(&self.light).chain(&self.extra_lights) {
            if l.id == 0
                || l.id > 16_777_215
                || !ids.insert(l.id)
                || !valid_quad(l.center, l.u, l.v)
                || !l.radiance.finite()
                || l.radiance.0.iter().any(|x| *x < 0.)
            {
                return Err("invalid light".into());
            }
        }
        self.resolve_passes()
    }
}
fn valid_quad(c: V, u: V, v: V) -> bool {
    c.finite()
        && u.finite()
        && v.finite()
        && u.cross(v).len() > 1e-6
        && u.dot(v).abs() / (u.len() * v.len()) < 1e-5
}
#[derive(Clone, Copy)]
struct Ray {
    origin: V,
    dir: V,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pixel {
    /// Scene-linear beauty, associated with film alpha when transparency is enabled.
    pub beauty: V,
    /// Fraction of actual primary samples hitting an opaque surface or emitter.
    pub coverage: f32,
    /// Film alpha: coverage for transparent film, one for opaque film.
    pub alpha: f32,
    /// All weighted rectangle-light contributions: NEE and MIS emitter hits.
    pub rectangle_radiance: V,
    /// Weighted secondary-ray environment escapes, excluding camera background.
    pub environment_radiance: V,
    /// Weighted direct diffuse rectangle-light radiance (depth-0 NEE and depth-1 MIS emitter hit).
    pub direct_diffuse: V,
    /// Weighted indirect diffuse rectangle-light radiance (depth>=1 NEE and depth>=2 MIS emitter hit).
    pub indirect_diffuse: V,
    /// Weighted direct specular rectangle-light radiance (depth-0 NEE and depth-1 MIS emitter hit).
    pub direct_specular: V,
    /// Weighted indirect specular rectangle-light radiance (depth>=1 NEE and depth>=2 MIS emitter hit).
    pub indirect_specular: V,
    /// Primary-ray emission from oriented front faces of rectangle emitters (depth 0).
    pub emission: V,
    pub albedo: V,
    pub normal: V,
    pub depth: f32,
    pub id: u32,
}
#[derive(Clone, Copy)]
struct Hit {
    dist: f32,
    n: V,
    material: usize,
    id: u32,
}
fn quad(ray: Ray, center: V, u: V, v: V) -> Option<(f32, V)> {
    let n = u.cross(v).unit();
    let denom = n.dot(ray.dir);
    if denom.abs() < 1e-7 {
        return None;
    }
    let t = n.dot(center - ray.origin) / denom;
    if t <= 1e-4 {
        return None;
    }
    let p = ray.origin + ray.dir * t - center;
    if p.dot(u).abs() > u.dot(u) || p.dot(v).abs() > v.dot(v) {
        return None;
    }
    Some((t, if denom < 0. { n } else { -n }))
}
fn intersect(ray: Ray, shape: &Shape) -> Option<(f32, V)> {
    match *shape {
        Shape::Sphere { center, radius } => {
            let oc = ray.origin - center;
            let b = oc.dot(ray.dir);
            let d = b * b - (oc.dot(oc) - radius * radius);
            if d < 0. {
                return None;
            }
            let near = -b - d.sqrt();
            let far = -b + d.sqrt();
            let t = if near > 1e-4 { near } else { far };
            if t <= 1e-4 {
                return None;
            }
            let n = (ray.origin + ray.dir * t - center).unit();
            Some((t, if n.dot(ray.dir) < 0. { n } else { -n }))
        }
        Shape::Quad { center, u, v } => quad(ray, center, u, v),
        Shape::Triangle { a, b, c } => {
            let ab = b - a;
            let ac = c - a;
            let cross = ray.dir.cross(ac);
            let det = ab.dot(cross);
            if det.abs() < 1e-7 {
                return None;
            }
            let u = (ray.origin - a).dot(cross) / det;
            if !(0.0..=1.).contains(&u) {
                return None;
            }
            let q = (ray.origin - a).cross(ab);
            let v = ray.dir.dot(q) / det;
            if v < 0. || u + v > 1. {
                return None;
            }
            let t = ac.dot(q) / det;
            if t <= 1e-4 {
                return None;
            }
            let n = ab.cross(ac).unit();
            Some((t, if n.dot(ray.dir) < 0. { n } else { -n }))
        }
    }
}
#[derive(Clone, Copy)]
struct Bounds {
    lo: V,
    hi: V,
}
impl Bounds {
    fn points(points: &[V]) -> Self {
        let mut lo = V::splat(f32::INFINITY);
        let mut hi = V::splat(-f32::INFINITY);
        for p in points {
            for i in 0..3 {
                lo.0[i] = lo.0[i].min(p.0[i]);
                hi.0[i] = hi.0[i].max(p.0[i]);
            }
        }
        Self { lo, hi }
    }
    fn shape(s: &Shape) -> Self {
        let b = match *s {
            Shape::Sphere { center, radius } => Self {
                lo: center - V::splat(radius),
                hi: center + V::splat(radius),
            },
            Shape::Quad { center, u, v } => Self::points(&[
                center - u - v,
                center + u - v,
                center + u + v,
                center - u + v,
            ]),
            Shape::Triangle { a, b, c } => Self::points(&[a, b, c]),
        };
        Self {
            lo: b.lo - V::splat(1e-5),
            hi: b.hi + V::splat(1e-5),
        }
    }
    fn union(self, b: Self) -> Self {
        Self {
            lo: V::new(
                self.lo.0[0].min(b.lo.0[0]),
                self.lo.0[1].min(b.lo.0[1]),
                self.lo.0[2].min(b.lo.0[2]),
            ),
            hi: V::new(
                self.hi.0[0].max(b.hi.0[0]),
                self.hi.0[1].max(b.hi.0[1]),
                self.hi.0[2].max(b.hi.0[2]),
            ),
        }
    }
    fn near(self, r: Ray, max: f32) -> Option<f32> {
        let mut lo = 0.0001f32;
        let mut hi = max;
        for i in 0..3 {
            if r.dir.0[i].abs() < 1e-12 {
                if r.origin.0[i] < self.lo.0[i] || r.origin.0[i] > self.hi.0[i] {
                    return None;
                }
            } else {
                let a = (self.lo.0[i] - r.origin.0[i]) / r.dir.0[i];
                let b = (self.hi.0[i] - r.origin.0[i]) / r.dir.0[i];
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
                if hi < lo {
                    return None;
                }
            }
        }
        Some(lo)
    }
}
enum Node {
    Leaf {
        bounds: Bounds,
        ids: Vec<usize>,
    },
    Branch {
        bounds: Bounds,
        left: Box<Node>,
        right: Box<Node>,
    },
}
impl Node {
    fn bounds(&self) -> Bounds {
        match self {
            Self::Leaf { bounds, .. } | Self::Branch { bounds, .. } => *bounds,
        }
    }
    fn build(bounds: &[Bounds], mut ids: Vec<usize>) -> Self {
        let all = ids
            .iter()
            .map(|i| bounds[*i])
            .reduce(|a, b| a.union(b))
            .unwrap();
        if ids.len() <= 4 {
            return Self::Leaf { bounds: all, ids };
        }
        let span = all.hi - all.lo;
        let axis = (0..3)
            .max_by(|a, b| span.0[*a].total_cmp(&span.0[*b]))
            .unwrap();
        ids.sort_by(|a, b| {
            (bounds[*a].lo.0[axis] + bounds[*a].hi.0[axis])
                .total_cmp(&(bounds[*b].lo.0[axis] + bounds[*b].hi.0[axis]))
                .then(a.cmp(b))
        });
        let right = ids.split_off(ids.len() / 2);
        Self::Branch {
            bounds: all,
            left: Box::new(Self::build(bounds, ids)),
            right: Box::new(Self::build(bounds, right)),
        }
    }
    fn query(
        &self,
        job: &Job,
        r: Ray,
        max: f32,
        best: &mut Option<(usize, Hit)>,
        s: &mut Counters,
    ) {
        s.aabb_tests += 1;
        if self
            .bounds()
            .near(r, best.map_or(max, |x| x.1.dist))
            .is_none()
        {
            return;
        }
        match self {
            Self::Leaf { ids, .. } => {
                for &i in ids {
                    test_object(job, i, r, max, best, s)
                }
            }
            Self::Branch { left, right, .. } => {
                s.aabb_tests += 2;
                let limit = best.map_or(max, |x| x.1.dist);
                let a = left.bounds().near(r, limit);
                let b = right.bounds().near(r, limit);
                match (a, b) {
                    (Some(a), Some(b)) => {
                        if a <= b {
                            left.query(job, r, max, best, s);
                            right.query(job, r, max, best, s)
                        } else {
                            right.query(job, r, max, best, s);
                            left.query(job, r, max, best, s)
                        }
                    }
                    (Some(_), None) => left.query(job, r, max, best, s),
                    (None, Some(_)) => right.query(job, r, max, best, s),
                    (None, None) => {}
                }
            }
        }
    }
}
fn test_object(
    job: &Job,
    i: usize,
    r: Ray,
    max: f32,
    best: &mut Option<(usize, Hit)>,
    s: &mut Counters,
) {
    s.primitive_tests += 1;
    let o = &job.objects[i];
    if let Some((dist, n)) = intersect(r, &o.shape)
        && dist < max
        && best
            .as_ref()
            .is_none_or(|(j, h)| dist < h.dist || (dist == h.dist && i < *j))
    {
        *best = Some((
            i,
            Hit {
                dist,
                n,
                material: o.material,
                id: o.id,
            },
        ))
    }
}
struct LightEntry<'a> {
    light: &'a Light,
    normal: V,
    pmf: f32,
    cdf: f32,
}
struct LightTable<'a> {
    entries: Vec<LightEntry<'a>>,
}
impl<'a> LightTable<'a> {
    fn new(job: &'a Job) -> Self {
        let raw: Vec<&'a Light> = std::iter::once(&job.light)
            .chain(&job.extra_lights)
            .collect();
        let n = raw.len();
        let powers: Vec<f64> = raw
            .iter()
            .map(|l| {
                let area = 4. * l.u.cross(l.v).len() as f64;
                let lum = 0.2126 * l.radiance.0[0] as f64
                    + 0.7152 * l.radiance.0[1] as f64
                    + 0.0722 * l.radiance.0[2] as f64;
                (lum.max(0.) * std::f64::consts::PI * area).max(0.)
            })
            .collect();
        let total_power: f64 = powers.iter().sum();
        let use_power = job.light_selection == LightSelection::Power
            && total_power > 0.
            && total_power.is_finite();
        let mut accum = 0f32;
        let mut last_positive = 0usize;
        let mut entries = Vec::with_capacity(n);
        for (i, &light) in raw.iter().enumerate() {
            let pmf = if use_power {
                (powers[i] / total_power) as f32
            } else {
                1. / n as f32
            };
            accum += pmf;
            if pmf > 0. {
                last_positive = i;
            }
            entries.push(LightEntry {
                light,
                normal: light.u.cross(light.v).unit(),
                pmf,
                cdf: accum,
            });
        }
        entries[last_positive].cdf = 1.;
        Self { entries }
    }
    fn len(&self) -> usize {
        self.entries.len()
    }
    fn select(&self, u: f32) -> (usize, &LightEntry<'a>) {
        if self.entries.len() == 1 {
            return (0, &self.entries[0]);
        }
        let mut last_pos = 0usize;
        for (i, entry) in self.entries.iter().enumerate() {
            if entry.pmf > 0. {
                last_pos = i;
                if u < entry.cdf {
                    return (i, entry);
                }
            }
        }
        (last_pos, &self.entries[last_pos])
    }
    fn closest_hit(&self, r: Ray, max: f32) -> Option<(usize, f32, V)> {
        let mut best: Option<(usize, f32, V)> = None;
        for (i, entry) in self.entries.iter().enumerate() {
            let limit = best.map_or(max, |(_, d, _)| d);
            if let Some((t, n)) = quad(r, entry.light.center, entry.light.u, entry.light.v)
                && t < limit
            {
                best = Some((i, t, n));
            }
        }
        best
    }
    fn occluded_except(&self, r: Ray, max: f32, exclude: usize) -> bool {
        if self.entries.len() <= 1 {
            return false;
        }
        for (i, entry) in self.entries.iter().enumerate() {
            if i == exclude {
                continue;
            }
            if let Some((t, _)) = quad(r, entry.light.center, entry.light.u, entry.light.v)
                && t < max
            {
                return true;
            }
        }
        false
    }
}
struct Scene<'a> {
    job: &'a Job,
    bvh: Option<Node>,
    lights: LightTable<'a>,
}
impl<'a> Scene<'a> {
    fn new(job: &'a Job) -> Self {
        let bvh = if job.acceleration == Acceleration::Bvh && !job.objects.is_empty() {
            let b = job
                .objects
                .iter()
                .map(|o| Bounds::shape(&o.shape))
                .collect::<Vec<_>>();
            Some(Node::build(&b, (0..b.len()).collect()))
        } else {
            None
        };
        Self {
            job,
            bvh,
            lights: LightTable::new(job),
        }
    }
    fn hit(&self, r: Ray, max: f32, s: &mut Counters) -> Option<Hit> {
        let mut best = None;
        if let Some(root) = &self.bvh {
            root.query(self.job, r, max, &mut best, s)
        } else {
            for i in 0..self.job.objects.len() {
                test_object(self.job, i, r, max, &mut best, s)
            }
        }
        best.map(|(_, h)| h)
    }
}
#[cfg(test)]
fn hit(job: &Job, r: Ray, max: f32) -> Option<Hit> {
    Scene::new(job).hit(r, max, &mut Counters::default())
}
struct Basis {
    forward: V,
    right: V,
    up: V,
    scale: f32,
}
impl Basis {
    fn camera(job: &Job) -> Self {
        let c = &job.camera;
        let forward = (c.target - c.position).unit();
        let right = forward.cross(c.up).unit();
        Self {
            forward,
            right,
            up: right.cross(forward),
            scale: (c.vertical_fov_deg.to_radians() * 0.5).tan(),
        }
    }
    fn ray(&self, job: &Job, x: f32, y: f32) -> Ray {
        let sx =
            (2. * x / job.width as f32 - 1.) * self.scale * job.width as f32 / job.height as f32;
        let sy = (1. - 2. * y / job.height as f32) * self.scale;
        Ray {
            origin: job.camera.position,
            dir: (self.forward + self.right * sx + self.up * sy).unit(),
        }
    }
}
fn mix(a: V, b: V, t: f32) -> V {
    a * (1. - t) + b * t
}
#[derive(Clone, Copy, Default)]
struct BsdfLobes {
    diffuse: V,
    specular: V,
}
impl BsdfLobes {
    fn total(self) -> V {
        self.diffuse + self.specular
    }
}
fn bsdf_lobes(m: &Material, n: V, wo: V, wi: V) -> BsdfLobes {
    let nv = n.dot(wo).max(0.);
    let nl = n.dot(wi).max(0.);
    if nv < 1e-6 || nl < 1e-6 {
        return BsdfLobes::default();
    }
    let h = (wi + wo).unit();
    let nh = n.dot(h).max(0.);
    let vh = wo.dot(h).max(0.);
    let a = m.roughness * m.roughness;
    let a2 = a * a;
    let d = ggx_d(m, nh);
    let g1 = |nv: f32| 2. * nv / (nv + (a2 + (1. - a2) * nv * nv).sqrt());
    let f0 = mix(V::splat(0.04), m.base_color, m.metallic);
    let f = f0 + (V::splat(1.) - f0) * (1. - vh).powi(5);
    let specular = f * (d * g1(nv) * g1(nl) / (4. * nv * nl));
    let diffuse = (V::splat(1.) - f) * m.base_color * ((1. - m.metallic) / PI);
    BsdfLobes { diffuse, specular }
}
#[cfg(test)]
fn bsdf(m: &Material, n: V, wo: V, wi: V) -> V {
    bsdf_lobes(m, n, wo, wi).total()
}
// Specular choice supports the original NDF and the spherical-cap GGX VNDF; diffuse is cosine hemisphere.
// Null events (sampled microfacet facing away or reflected below the macro surface) terminate without resampling.
fn spec_prob(m: &Material) -> f32 {
    0.25 + 0.75 * m.metallic
}
fn ggx_d(m: &Material, nh: f32) -> f32 {
    let a = m.roughness * m.roughness;
    let a2 = a * a;
    let t = (1. - nh * nh) + a2 * nh * nh;
    a2 / (PI * t * t)
}
fn bsdf_pdf(m: &Material, n: V, wo: V, wi: V, method: MicrofacetSampling) -> f32 {
    let nl = n.dot(wi);
    if nl <= 0. || n.dot(wo) <= 0. {
        return 0.;
    }
    let h = (wo + wi).unit();
    let vh = wo.dot(h);
    let nh = n.dot(h).max(0.);
    if vh <= 0. {
        return 0.;
    }
    let d = ggx_d(m, nh);
    let weighted_spec = match method {
        MicrofacetSampling::Ndf => spec_prob(m) * d * nh / (4. * vh),
        MicrofacetSampling::Vndf => {
            // Heitz (2018) eqs. 3,17. Cancel wh with reflection Jacobian and simplify G1/nv.
            let nv = n.dot(wo);
            let a = m.roughness * m.roughness;
            let a2 = a * a;
            spec_prob(m) * d / (2. * (nv + (a2 + (1. - a2) * nv * nv).sqrt()))
        }
    };
    weighted_spec + (1. - spec_prob(m)) * nl / PI
}
fn local_to_world(n: V, l: V) -> V {
    let tangent = if n.0[1].abs() < 0.99 {
        V::new(0., 1., 0.).cross(n).unit()
    } else {
        V::new(1., 0., 0.).cross(n).unit()
    };
    let bitangent = n.cross(tangent);
    (tangent * l.0[0] + bitangent * l.0[1] + n * l.0[2]).unit()
}
// Dupuy & Benyoub (2023), DOI: 10.1111/cgf.14867. Sample the stretched hemisphere's
// reflected spherical cap uniformly, construct the half vector, and map back to ellipsoid.
// Isotropic world-space form avoids building a separate stretched-view tangent frame.
fn visible_normal(n: V, wo: V, alpha: f32, u: f32, phi: f32) -> Option<V> {
    let stretched = (wo * alpha + n * ((1. - alpha) * wo.dot(n))).unit();
    let cap_height = 1. - u * (1. + stretched.dot(n));
    let circle_radius = (1. - cap_height * cap_height).max(0.).sqrt();
    let direction = local_to_world(
        n,
        V::new(
            circle_radius * phi.cos(),
            circle_radius * phi.sin(),
            cap_height,
        ),
    );
    let halfway = direction + stretched;
    let h = halfway * alpha + n * ((1. - alpha) * halfway.dot(n).max(0.));
    if h.dot(h) == 0. { None } else { Some(h.unit()) }
}
fn sample_bsdf(
    m: &Material,
    n: V,
    wo: V,
    r: &mut Rng,
    method: MicrofacetSampling,
) -> Option<(V, f32)> {
    let choose = r.uniform();
    let u = r.uniform();
    let phi = 2. * PI * r.uniform();
    let wi = if choose < spec_prob(m) {
        let a = m.roughness * m.roughness;
        let h = match method {
            MicrofacetSampling::Ndf => {
                let a2 = a * a;
                let cos = ((1. - u) / ((1. - u) + a2 * u)).sqrt();
                let sin = (1. - cos * cos).max(0.).sqrt();
                local_to_world(n, V::new(sin * phi.cos(), sin * phi.sin(), cos))
            }
            MicrofacetSampling::Vndf => visible_normal(n, wo, a, u, phi)?,
        };
        let wh = wo.dot(h);
        if wh <= 0. {
            return None;
        }
        (h * (2. * wh) - wo).unit()
    } else {
        let sin = u.sqrt();
        let cos = (1. - u).sqrt();
        local_to_world(n, V::new(sin * phi.cos(), sin * phi.sin(), cos))
    };
    if n.dot(wi) <= 0. {
        return None;
    }
    let pdf = bsdf_pdf(m, n, wo, wi, method);
    if pdf <= 0. { None } else { Some((wi, pdf)) }
}
fn power(a: f32, b: f32) -> f32 {
    let m = a.max(b);
    if m <= 0. {
        return 0.;
    }
    let a = a / m;
    let b = b / m;
    a * a / (a * a + b * b)
}
fn light_pdf(l: &Light, p: V, lp: V) -> f32 {
    let delta = lp - p;
    let d2 = delta.dot(delta);
    let wi = delta / d2.sqrt();
    let cosine = l.u.cross(l.v).unit().dot(-wi);
    if cosine <= 0. {
        0.
    } else {
        d2 / (4. * l.u.cross(l.v).len() * cosine)
    }
}
// Independent randomized 2-D jittered cells for camera, NEE, and BSDF directions;
// independent 1-D strata for light selection (multi-light) and BSDF mixture choice.
// Each requested finite sample budget is stratified, including non-powers of two.
struct Stratified {
    pixel_key: u64,
    index: u32,
    count: u32,
    nx: u32,
    multi_light: bool,
    dim: u32,
    last_group: u32,
    cell: u32,
}
// Deterministic, seeded, dimension-aware Halton sequence using distinct prime bases per
// path dimension and per-pixel, per-dimension Cranley-Patterson rotation for unbiased
// repeated-seed variance estimation while preserving exact 1D stratification.
// Covers full max_bounces=12 with multi-light (2 + 12 * 6 = 74 path dimensions).
const PRIMES: [u32; 74] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
    101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193,
    197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307,
    311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373,
];
struct Halton {
    pixel_key: u64,
    index: u32,
    dim: u32,
}
enum Rng {
    Random(u64),
    Stratified(Stratified),
    Halton(Halton),
}
fn radical_inverse(mut index: u32, base: u32) -> f64 {
    if base == 2 {
        return (index.reverse_bits() as f64) * (1.0 / 4294967296.0);
    }
    let mut reversed = 0u64;
    let mut denom = 1u64;
    while index > 0 {
        let next = index / base;
        reversed = reversed * base as u64 + (index - next * base) as u64;
        denom *= base as u64;
        index = next;
    }
    reversed as f64 / denom as f64
}
fn hash(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
fn unit24(z: u64) -> f32 {
    (z >> 40) as f32 / 16777216.
}
fn grid_width(count: u32) -> u32 {
    let mut nx = (count as f32).sqrt() as u32;
    while !count.is_multiple_of(nx) {
        nx -= 1
    }
    nx
}
// Invertible permutation over a power-of-two domain; cycle walk restricts it to 0..count.
// Each operation is bijective on the masked domain, incl multiplication by an odd key.
fn permute(index: u32, count: u32, key: u64) -> u32 {
    let mask = count.next_power_of_two() - 1;
    let k = key as u32;
    let odd = ((key >> 32) as u32) | 1;
    let mut x = index;
    loop {
        x = x.wrapping_add(k) & mask;
        x ^= x >> 3;
        x = x.wrapping_mul(odd) & mask;
        x ^= x >> 5;
        x = x.wrapping_add((key >> 15) as u32) & mask;
        if x < count {
            return x;
        }
    }
}
impl Rng {
    fn new(seed: u64, index: u64) -> Self {
        Self::Random(hash(seed ^ hash(index.wrapping_add(0x9e3779b97f4a7c15))))
    }
    fn stratified(
        seed: u64,
        pixel: u64,
        sample: u32,
        count: u32,
        nx: u32,
        multi_light: bool,
    ) -> Self {
        Self::Stratified(Stratified {
            pixel_key: hash(seed ^ hash(pixel)),
            index: sample,
            count,
            nx,
            multi_light,
            dim: 0,
            last_group: u32::MAX,
            cell: 0,
        })
    }
    fn halton(seed: u64, pixel: u64, sample: u32) -> Self {
        Self::Halton(Halton {
            pixel_key: hash(seed ^ hash(pixel.wrapping_add(0x517cc1b727220a95))),
            index: sample,
            dim: 0,
        })
    }
    fn uniform(&mut self) -> f32 {
        match self {
            Self::Random(state) => {
                *state = state.wrapping_add(0x9e3779b97f4a7c15);
                unit24(hash(*state))
            }
            Self::Stratified(s) => {
                let dim = s.dim;
                s.dim += 1;
                let (group, coordinate, group_width) = if dim < 2 {
                    (0, dim, s.nx)
                } else if s.multi_light {
                    let bounce = (dim - 2) / 6;
                    let d = (dim - 2) % 6;
                    match d {
                        0 => (1 + bounce * 4, 0, s.count),
                        1 | 2 => (2 + bounce * 4, d - 1, s.nx),
                        3 => (3 + bounce * 4, 0, s.count),
                        _ => (4 + bounce * 4, d - 4, s.nx),
                    }
                } else {
                    let bounce = (dim - 2) / 5;
                    let d = (dim - 2) % 5;
                    match d {
                        0 | 1 => (1 + bounce * 3, d, s.nx),
                        2 => (2 + bounce * 3, 0, s.count),
                        _ => (3 + bounce * 3, d - 3, s.nx),
                    }
                };
                if group != s.last_group {
                    s.last_group = group;
                    s.cell = permute(s.index, s.count, hash(s.pixel_key ^ hash(group as u64)));
                }
                let (stratum, size) = if coordinate == 0 {
                    (s.cell % group_width, group_width)
                } else {
                    (s.cell / group_width, s.count / group_width)
                };
                let jitter = unit24(hash(
                    s.pixel_key
                        ^ hash(0x619420ab_207d3419u64 ^ ((dim as u64) << 32) ^ (s.index as u64)),
                ));
                (((stratum as f64 + jitter as f64) / size as f64) as f32)
                    .min(f32::from_bits(0x3f7fffff))
            }
            Self::Halton(q) => {
                let dim = q.dim as usize;
                q.dim += 1;
                let dim_key = hash(q.pixel_key ^ hash((dim as u64).wrapping_add(1)));
                let raw = if let Some(&base) = PRIMES.get(dim) {
                    radical_inverse(q.index, base)
                } else {
                    // Weyl fallback beyond the 74-prime table.
                    (q.index as f64 * 0.6180339887498949).fract()
                };
                let cp = unit24(hash(dim_key ^ 0x517cc1b727220a95)) as f64;
                let val = (raw + cp).fract() as f32;
                val.min(f32::from_bits(0x3f7fffff))
            }
        }
    }
}
#[derive(Default, Serialize)]
pub struct Counters {
    pub primary_rays: u64,
    pub secondary_rays: u64,
    pub shadow_rays: u64,
    pub blocked_shadow_rays: u64,
    pub primitive_tests: u64,
    pub aabb_tests: u64,
    pub emitter_hits: u64,
    pub indirect_surface_events: u64,
    pub null_bsdf_events: u64,
}
impl Counters {
    fn merge(&mut self, b: Self) {
        self.primary_rays += b.primary_rays;
        self.secondary_rays += b.secondary_rays;
        self.shadow_rays += b.shadow_rays;
        self.blocked_shadow_rays += b.blocked_shadow_rays;
        self.primitive_tests += b.primitive_tests;
        self.aabb_tests += b.aabb_tests;
        self.emitter_hits += b.emitter_hits;
        self.indirect_surface_events += b.indirect_surface_events;
        self.null_bsdf_events += b.null_bsdf_events;
    }
}
#[derive(Default)]
struct PathSample {
    beauty: V,
    rectangle_radiance: V,
    environment_radiance: V,
    direct_diffuse: V,
    indirect_diffuse: V,
    direct_specular: V,
    indirect_specular: V,
    emission: V,
    covered: bool,
}
fn shade(scene: &Scene, mut r: Ray, rng: &mut Rng, stats: &mut Counters) -> PathSample {
    let job = scene.job;
    let multi_light = scene.lights.len() > 1;
    let mut sample = PathSample::default();
    let mut throughput = V::splat(1.);
    // First-bounce lobe partition: diffuse_throughput + specular_throughput == throughput for depth >= 1.
    let mut diffuse_throughput = V::default();
    let mut specular_throughput = V::default();
    let mut previous: Option<(V, f32)> = None;
    for depth in 0..=job.max_bounces {
        if depth == 0 {
            stats.primary_rays += 1
        } else {
            stats.secondary_rays += 1
        }
        let h = scene.hit(r, f32::INFINITY, stats);
        let max_t = h.map_or(f32::INFINITY, |h| h.dist);
        if let Some((li, t, _)) = scene.lights.closest_hit(r, max_t) {
            let entry = &scene.lights.entries[li];
            // Emitters are opaque on both sides; emit from the oriented front only.
            if depth == 0 {
                sample.covered = true;
            }
            if entry.normal.dot(-r.dir) > 0. {
                stats.emitter_hits += 1;
                let weight = previous.map_or(1., |(p, pdf)| {
                    let pdf_l = entry.pmf * light_pdf(entry.light, p, r.origin + r.dir * t);
                    power(pdf, pdf_l)
                });
                let emitted = entry.light.radiance * weight;
                let contribution = throughput * emitted;
                sample.beauty = sample.beauty + contribution;
                sample.rectangle_radiance = sample.rectangle_radiance + contribution;
                match depth {
                    0 => sample.emission = sample.emission + contribution,
                    1 => {
                        sample.direct_diffuse =
                            sample.direct_diffuse + diffuse_throughput * emitted;
                        sample.direct_specular =
                            sample.direct_specular + specular_throughput * emitted;
                    }
                    _ => {
                        sample.indirect_diffuse =
                            sample.indirect_diffuse + diffuse_throughput * emitted;
                        sample.indirect_specular =
                            sample.indirect_specular + specular_throughput * emitted;
                    }
                }
            }
            break;
        }
        let Some(h) = h else {
            if depth == 0 {
                if !job.transparent_background {
                    sample.beauty = sample.beauty + throughput * job.background;
                }
            } else {
                let contribution = throughput * job.environment;
                sample.beauty = sample.beauty + contribution;
                sample.environment_radiance = sample.environment_radiance + contribution;
            }
            break;
        };
        if depth == 0 {
            sample.covered = true;
        }
        if depth == job.max_bounces {
            break;
        }
        if depth > 0 {
            stats.indirect_surface_events += 1
        }
        let p = r.origin + r.dir * h.dist;
        let wo = -r.dir;
        let m = &job.materials[h.material];
        let (light_idx, entry) = if multi_light {
            scene.lights.select(rng.uniform())
        } else {
            (0, &scene.lights.entries[0])
        };
        let l = entry.light;
        let lp = l.center + l.u * (2. * rng.uniform() - 1.) + l.v * (2. * rng.uniform() - 1.);
        let delta = lp - p;
        let dist = delta.len();
        let wi = delta / dist;
        let nl = h.n.dot(wi).max(0.);
        let pdf_l = entry.pmf * light_pdf(l, p, lp);
        if nl > 0. && pdf_l > 0. {
            stats.shadow_rays += 1;
            let shadow = Ray {
                origin: p + h.n * 1e-4,
                dir: wi,
            };
            if scene.hit(shadow, dist - 2e-4, stats).is_some()
                || scene.lights.occluded_except(shadow, dist - 2e-4, light_idx)
            {
                stats.blocked_shadow_rays += 1
            } else {
                let pdf_b = bsdf_pdf(m, h.n, wo, wi, job.microfacet_sampling);
                let lobes = bsdf_lobes(m, h.n, wo, wi);
                let total_bsdf = lobes.total();
                let weight = nl * power(pdf_l, pdf_b) / pdf_l;
                let contribution = throughput * total_bsdf * l.radiance * weight;
                sample.beauty = sample.beauty + contribution;
                sample.rectangle_radiance = sample.rectangle_radiance + contribution;
                if depth == 0 {
                    sample.direct_diffuse =
                        sample.direct_diffuse + throughput * lobes.diffuse * l.radiance * weight;
                    sample.direct_specular =
                        sample.direct_specular + throughput * lobes.specular * l.radiance * weight;
                } else {
                    sample.indirect_diffuse = sample.indirect_diffuse
                        + diffuse_throughput * total_bsdf * l.radiance * weight;
                    sample.indirect_specular = sample.indirect_specular
                        + specular_throughput * total_bsdf * l.radiance * weight;
                }
            }
        }
        let Some((wi, pdf)) = sample_bsdf(m, h.n, wo, rng, job.microfacet_sampling) else {
            stats.null_bsdf_events += 1;
            break;
        };
        let lobes = bsdf_lobes(m, h.n, wo, wi);
        let scale = h.n.dot(wi).max(0.) / pdf;
        if depth == 0 {
            diffuse_throughput = throughput * lobes.diffuse * scale;
            specular_throughput = throughput * lobes.specular * scale;
        } else {
            let factor = lobes.total() * scale;
            diffuse_throughput = diffuse_throughput * factor;
            specular_throughput = specular_throughput * factor;
        }
        throughput = throughput * lobes.total() * scale;
        previous = Some((p, pdf));
        r = Ray {
            origin: p + h.n * 1e-4,
            dir: wi,
        };
    }
    sample
}
fn render(job: &Job) -> (Vec<Pixel>, Counters) {
    let basis = Basis::camera(job);
    let scene = Scene::new(job);
    let multi_light = scene.lights.len() > 1;
    let nx = grid_width(job.samples);
    let width = job.width;
    let mut pix = vec![Pixel::default(); width * job.height];
    let chunk = width * job.height.div_ceil(job.threads);
    let results = std::thread::scope(|scope| {
        let mut jobs = vec![];
        for (segment, row) in pix.chunks_mut(chunk).enumerate() {
            let basis = &basis;
            let scene = &scene;
            jobs.push(scope.spawn(move || {
                let mut stats = Counters::default();
                for (offset, px) in row.iter_mut().enumerate() {
                    let i = segment * chunk + offset;
                    let (x, y) = ((i % width) as f32, (i / width) as f32);
                    let mut sum = V::default();
                    let mut rectangle = V::default();
                    let mut environment = V::default();
                    let mut direct_diffuse = V::default();
                    let mut indirect_diffuse = V::default();
                    let mut direct_specular = V::default();
                    let mut indirect_specular = V::default();
                    let mut emission = V::default();
                    let mut covered = 0u32;
                    for sample in 0..job.samples {
                        let mut rng = match job.sampling {
                            Sampling::Random => {
                                Rng::new(job.seed, (i as u64) * 4096 + sample as u64)
                            }
                            Sampling::Stratified => Rng::stratified(
                                job.seed,
                                i as u64,
                                sample,
                                job.samples,
                                nx,
                                multi_light,
                            ),
                            Sampling::Halton => Rng::halton(job.seed, i as u64, sample),
                        };
                        let r = basis.ray(job, x + rng.uniform(), y + rng.uniform());
                        let value = shade(scene, r, &mut rng, &mut stats);
                        sum = sum + value.beauty;
                        rectangle = rectangle + value.rectangle_radiance;
                        environment = environment + value.environment_radiance;
                        direct_diffuse = direct_diffuse + value.direct_diffuse;
                        indirect_diffuse = indirect_diffuse + value.indirect_diffuse;
                        direct_specular = direct_specular + value.direct_specular;
                        indirect_specular = indirect_specular + value.indirect_specular;
                        emission = emission + value.emission;
                        covered += u32::from(value.covered);
                    }
                    let inv_samples = 1. / job.samples as f32;
                    px.beauty = sum * inv_samples;
                    px.rectangle_radiance = rectangle * inv_samples;
                    px.environment_radiance = environment * inv_samples;
                    px.direct_diffuse = direct_diffuse * inv_samples;
                    px.indirect_diffuse = indirect_diffuse * inv_samples;
                    px.direct_specular = direct_specular * inv_samples;
                    px.indirect_specular = indirect_specular * inv_samples;
                    px.emission = emission * inv_samples;
                    px.coverage = covered as f32 / job.samples as f32;
                    px.alpha = if job.transparent_background {
                        px.coverage
                    } else {
                        1.
                    };
                    let r = basis.ray(job, x + 0.5, y + 0.5);
                    let h = scene.hit(r, f32::INFINITY, &mut Counters::default());
                    let max_t = h.map_or(f32::INFINITY, |h| h.dist);
                    if let Some((li, t, n)) = scene.lights.closest_hit(r, max_t) {
                        px.id = scene.lights.entries[li].light.id;
                        px.normal = n;
                        px.depth = t * r.dir.dot(basis.forward);
                    } else if let Some(h) = h {
                        px.id = h.id;
                        px.normal = h.n;
                        px.albedo = job.materials[h.material].base_color;
                        px.depth = h.dist * r.dir.dot(basis.forward)
                    }
                }
                stats
            }));
        }
        jobs.into_iter()
            .map(|j| j.join().unwrap())
            .collect::<Vec<_>>()
    });
    let mut total = Counters::default();
    for r in results {
        total.merge(r);
    }
    (pix, total)
}

/// A borrowed job whose external values have been checked once.
pub struct PreparedJob<'a> {
    job: &'a Job,
    passes: Vec<Pass>,
}
impl Job {
    pub fn prepare(&self) -> Result<PreparedJob<'_>, String> {
        let passes = self.validate()?;
        Ok(PreparedJob { job: self, passes })
    }
}
/// Scene-linear pixels and actual work counters.
pub struct RenderOutput {
    pub pixels: Vec<Pixel>,
    pub counters: Counters,
    pub strata: Option<[u32; 2]>,
}
impl PreparedJob<'_> {
    pub fn passes(&self) -> &[Pass] {
        &self.passes
    }
    pub fn render(&self) -> RenderOutput {
        let (pixels, counters) = render(self.job);
        let strata = (self.job.sampling == Sampling::Stratified).then(|| {
            let w = grid_width(self.job.samples);
            [w, self.job.samples / w]
        });
        RenderOutput {
            pixels,
            counters,
            strata,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Job {
        let j: Job = serde_json::from_str(include_str!("../../../examples/spheres.json")).unwrap();
        j.validate().unwrap();
        j
    }
    #[test]
    fn center_camera_ray() {
        let j = fixture();
        let b = Basis::camera(&j);
        assert!((b.ray(&j, j.width as f32 / 2., j.height as f32 / 2.).dir - b.forward).len() < 1e-6)
    }
    #[test]
    fn sphere_visibility() {
        let j = fixture();
        let r = Ray {
            origin: V::new(0., 0.91, 4.),
            dir: V::new(0., 0., -1.),
        };
        let h = hit(&j, r, 10.).unwrap();
        assert_eq!(h.id, 3);
        assert!(hit(&j, r, 0.1).is_none());
        assert!((h.dist - 3.27).abs() < 1e-4)
    }
    #[test]
    fn ggx_energy_and_reciprocity() {
        let n = V::new(0., 1., 0.);
        let wo = V::new(0., 1., 0.);
        let m = Material {
            base_color: V::splat(0.8),
            metallic: 0.,
            roughness: 0.5,
        };
        let mut sum = V::default();
        let nr = 200000;
        let mut r = Rng::new(5, 0);
        for _ in 0..nr {
            let z = r.uniform();
            let phi = 2. * PI * r.uniform();
            let q = (1. - z * z).sqrt();
            let wi = V::new(q * phi.cos(), z, q * phi.sin());
            let f = bsdf(&m, n, wo, wi);
            assert!((f - bsdf(&m, n, wi, wo)).len() < 1e-4);
            sum = sum + f * (z * 2. * PI / nr as f32)
        }
        assert!(sum.0.iter().all(|v| *v > 0.6 && *v <= 1.0))
    }
    #[test]
    fn deterministic_across_thread_count() {
        let mut j = fixture();
        j.width = 16;
        j.height = 10;
        j.samples = 4;
        j.threads = 1;
        let (a, _) = render(&j);
        j.threads = 3;
        let (b, _) = render(&j);
        assert!(a.iter().zip(b.iter()).all(|(a, b)| a == b))
    }
    #[test]
    fn grazing_values_finite() {
        let mat = Material {
            base_color: V::new(0.8, 0.5, 0.2),
            metallic: 1.,
            roughness: 0.04,
        };
        let n = V::new(0., 1., 0.);
        let w = V::new(1., 0.001, 0.).unit();
        assert!(bsdf(&mat, n, w, V::new(-1., 0.001, 0.).unit()).finite());
        assert_eq!(bsdf(&mat, n, w, -w), V::default())
    }
    #[test]
    fn actual_frame_normal_is_unit() {
        let mut j = fixture();
        j.samples = 1;
        let (p, _) = render(&j);
        assert!(
            p.iter()
                .filter(|px| px.id > 0)
                .all(|px| (px.normal.len() - 1.).abs() < 1e-6)
        );
    }
    #[test]
    fn invalid_id() {
        let mut j = fixture();
        j.objects[0].id = j.objects[1].id;
        assert!(j.validate().is_err())
    }

    fn controlled() -> Job {
        let mut j = fixture();
        j.background = V::default();
        j.environment = V::default();
        j.objects.clear();
        j.materials = vec![Material {
            base_color: V::splat(0.7),
            metallic: 0.,
            roughness: 0.55,
        }];
        j.light = Light {
            id: 9,
            center: V::new(0., 2., 0.),
            u: V::new(1., 0., 0.),
            v: V::new(0., 0., 1.),
            radiance: V::splat(1.),
        };
        j.objects.push(Object {
            id: 1,
            material: 0,
            shape: Shape::Quad {
                center: V::default(),
                u: V::new(5., 0., 0.),
                v: V::new(0., 0., 5.),
            },
        });
        j.max_bounces = 1;
        j
    }
    fn estimate(j: &Job, r: Ray, ns: u32) -> (V, Counters) {
        let scene = Scene::new(j);
        let mut stats = Counters::default();
        let mut sum = [0f64; 3];
        for i in 0..ns {
            let l = shade(&scene, r, &mut Rng::new(125, i as u64), &mut stats).beauty;
            for (accum, value) in sum.iter_mut().zip(l.0) {
                *accum += value as f64;
            }
        }
        (V(sum.map(|x| (x / ns as f64) as f32)), stats)
    }
    #[test]
    fn direct_mis_matches_independent_area_quadrature() {
        let j = controlled();
        let n = V::new(0., 1., 0.);
        let l = &j.light;
        let ns = 256;
        let mut ref_sum = 0f64;
        for y in 0..ns {
            for x in 0..ns {
                let p = l.center
                    + l.u * (2. * (x as f32 + 0.5) / ns as f32 - 1.)
                    + l.v * (2. * (y as f32 + 0.5) / ns as f32 - 1.);
                let d2 = p.dot(p);
                let wi = p / d2.sqrt();
                ref_sum += (bsdf(&j.materials[0], n, n, wi).0[0] * wi.0[1] * wi.0[1] / d2) as f64;
            }
        }
        ref_sum *= 4. / (ns * ns) as f64;
        let (sample, stats) = estimate(
            &j,
            Ray {
                origin: V::new(0., 0.5, 0.),
                dir: -n,
            },
            100_000,
        );
        println!(
            "direct MISEstimate={} quadrature={} emitterHits={}",
            sample.0[0], ref_sum, stats.emitter_hits
        );
        assert!((sample.0[0] as f64 - ref_sum).abs() / ref_sum < 0.012);
        assert!(stats.emitter_hits > 0);
    }
    #[test]
    fn opaque_emitter_front_and_back_and_aov() {
        let mut j = controlled();
        j.objects.clear();
        j.width = 1;
        j.height = 1;
        j.samples = 1;
        j.camera.position = V::new(0., 3., 0.);
        j.camera.target = V::new(0., 2., 0.);
        j.camera.up = V::new(0., 0., 1.);
        let scene = Scene::new(&j);
        let down = Ray {
            origin: V::new(0., 3., 0.),
            dir: V::new(0., -1., 0.),
        };
        let up = Ray {
            origin: V::new(0., 1., 0.),
            dir: V::new(0., 1., 0.),
        };
        let mut c = Counters::default();
        assert_eq!(
            shade(&scene, down, &mut Rng::new(1, 0), &mut c).beauty,
            V::default()
        );
        assert_eq!(
            shade(&scene, up, &mut Rng::new(1, 0), &mut c).beauty,
            j.light.radiance
        );
        let (p, _) = render(&j);
        assert_eq!(p[0].id, 9);
        assert!((p[0].depth - 1.).abs() < 1e-6);
        assert_eq!(p[0].albedo, V::default());
        j.transparent_background = true;
        let back = shade(&Scene::new(&j), down, &mut Rng::new(1, 0), &mut c);
        let front = shade(&Scene::new(&j), up, &mut Rng::new(1, 0), &mut c);
        assert!(back.covered && front.covered);
        assert_eq!(back.beauty, V::default());
        assert_eq!(front.rectangle_radiance, j.light.radiance);
        assert_eq!(front.environment_radiance, V::default());
    }
    #[test]
    fn blocked_direct_but_secondary_wall_transport() {
        let mut j = controlled();
        j.light.center = V::new(0., 3., 0.);
        j.light.u = V::new(0.25, 0., 0.);
        j.light.v = V::new(0., 0., 0.25);
        j.objects.push(Object {
            id: 2,
            material: 0,
            shape: Shape::Quad {
                center: V::new(0., 1.2, 0.),
                u: V::new(0.45, 0., 0.),
                v: V::new(0., 0., 0.45),
            },
        });
        j.objects.push(Object {
            id: 3,
            material: 0,
            shape: Shape::Quad {
                center: V::new(2., 1.5, 0.),
                u: V::new(0., 1.4, 0.),
                v: V::new(0., 0., 1.4),
            },
        });
        let r = Ray {
            origin: V::new(0., 0.5, 0.),
            dir: V::new(0., -1., 0.),
        };
        let (a, ca) = estimate(&j, r, 20_000);
        j.max_bounces = 2;
        let (b, cb) = estimate(&j, r, 80_000);
        println!(
            "blocked direct={:?}; indirect={:?}; events={}",
            a, b, cb.indirect_surface_events
        );
        assert_eq!(a, V::default());
        assert_eq!(ca.blocked_shadow_rays, ca.shadow_rays);
        assert!(b.0[0] > 0.00005 && b.0[0] < 0.1);
        assert!(cb.indirect_surface_events > 1000);
    }
    #[test]
    fn bvh_matches_brute_force_and_triangle_queries() {
        let mut j = fixture();
        j.objects.clear();
        for i in 0..200 {
            let x = (i % 20) as f32 - 10.;
            let z = (i / 20) as f32 - 5.;
            j.objects.push(Object {
                id: 10 + i,
                material: 0,
                shape: Shape::Sphere {
                    center: V::new(x, 0.25, z),
                    radius: 0.25,
                },
            });
        }
        j.objects.push(Object {
            id: 2,
            material: 0,
            shape: Shape::Triangle {
                a: V::new(-15., 0., -15.),
                b: V::new(15., 0., -15.),
                c: V::new(15., 0., 15.),
            },
        });
        j.objects.push(Object {
            id: 3,
            material: 0,
            shape: Shape::Triangle {
                a: V::new(-15., 0., -15.),
                b: V::new(15., 0., 15.),
                c: V::new(-15., 0., 15.),
            },
        });
        let mut jb = j.clone();
        jb.acceleration = Acceleration::BruteForce;
        let a = Scene::new(&j);
        let b = Scene::new(&jb);
        let mut sa = Counters::default();
        let mut sb = Counters::default();
        let mut rng = Rng::new(32, 0);
        for _ in 0..4096 {
            let r = Ray {
                origin: V::new(rng.uniform() * 28. - 14., 5., rng.uniform() * 28. - 14.),
                dir: V::new(rng.uniform() - 0.5, -1., rng.uniform() - 0.5).unit(),
            };
            let ha = a.hit(r, 100., &mut sa);
            let hb = b.hit(r, 100., &mut sb);
            assert_eq!(
                ha.map(|h| (h.id, h.dist, h.n)),
                hb.map(|h| (h.id, h.dist, h.n))
            );
        }
        println!(
            "BVH primitive tests={} brute={} AABB tests={}",
            sa.primitive_tests, sb.primitive_tests, sa.aabb_tests
        );
        assert!(sa.primitive_tests < sb.primitive_tests / 4);
    }

    #[test]
    fn transparent_primary_coverage_and_associated_beauty() {
        let mut j = controlled();
        j.width = 1;
        j.height = 1;
        j.samples = 64;
        j.camera.position = V::new(0., 0., 2.);
        j.camera.target = V::default();
        j.camera.up = V::new(0., 1., 0.);
        j.camera.vertical_fov_deg = 60.;
        j.objects[0].shape = Shape::Quad {
            center: V::new(1., 0., 0.),
            u: V::new(1., 0., 0.),
            v: V::new(0., 2., 0.),
        };
        j.light.center = V::new(10., 10., 10.);
        j.light.radiance = V::default();
        j.environment = V::new(0.4, 0.5, 0.6);
        j.background = V::new(0.13, 0.21, 0.37);
        j.max_bounces = 2;
        j.transparent_background = true;
        let (transparent, stats) = render(&j);
        let p = transparent[0];
        assert_eq!(stats.primary_rays, 64);
        // Even stratified grid; exact half pixel is covered by the opaque quad.
        assert_eq!(p.coverage, 0.5);
        assert_eq!(p.alpha, 0.5);
        assert!(p.beauty.len() > 0.);
        assert_eq!(p.rectangle_radiance, V::default());
        assert_eq!(p.beauty, p.environment_radiance);
        j.transparent_background = false;
        let (opaque, opaque_stats) = render(&j);
        assert_eq!(opaque_stats.primary_rays, stats.primary_rays);
        assert_eq!(opaque[0].coverage, p.coverage);
        assert_eq!(opaque[0].alpha, 1.);
        assert_eq!(opaque[0].environment_radiance, p.environment_radiance);
        assert!((opaque[0].beauty - p.beauty - j.background * 0.5).len() < 1e-6);
        j.transparent_background = true;
        j.objects.clear();
        let (empty, _) = render(&j);
        assert_eq!(empty[0].alpha, 0.);
        assert_eq!(empty[0].beauty, V::default());
        assert_eq!(empty[0].environment_radiance, V::default());
    }

    #[test]
    fn radiance_aovs_reconstruct_and_transparency_preserves_weighted_light() {
        let mut j = fixture();
        j.width = 24;
        j.height = 16;
        j.samples = 32;
        j.environment = V::new(0.2, 0.3, 0.4);
        j.background = V::new(0.14, 0.07, 0.3);
        j.transparent_background = true;
        let (a, _) = render(&j);
        j.transparent_background = false;
        let (b, _) = render(&j);
        assert!(a.iter().any(|p| p.alpha > 0. && p.alpha < 1.));
        assert!(a.iter().any(|p| p.rectangle_radiance.len() > 0.));
        assert!(a.iter().any(|p| p.environment_radiance.len() > 0.));
        for (t, o) in a.iter().zip(b.iter()) {
            assert_eq!(t.coverage, o.coverage);
            assert_eq!(t.alpha, t.coverage);
            assert_eq!(o.alpha, 1.);
            assert_eq!(t.rectangle_radiance, o.rectangle_radiance);
            assert_eq!(t.environment_radiance, o.environment_radiance);
            assert!((t.beauty - t.rectangle_radiance - t.environment_radiance).len() < 1e-5);
            assert!((o.beauty - t.beauty - j.background * (1. - t.coverage)).len() < 1e-5);
            if t.alpha == 0. {
                assert_eq!(t.beauty, V::default());
            }
        }
    }

    #[test]
    fn bvh_and_brute_render_exact_match() {
        let mut j = fixture();
        j.width = 32;
        j.height = 20;
        j.samples = 8;
        let (a, _) = render(&j);
        j.acceleration = Acceleration::BruteForce;
        let (b, _) = render(&j);
        assert!(a.iter().zip(b.iter()).all(|(a, b)| a == b));
    }
    #[test]
    fn random_streams_not_shifted_across_pixels() {
        let mut a = Rng::new(9, 0);
        let mut b = Rng::new(9, 1);
        let x = [a.uniform(), a.uniform(), a.uniform()];
        let y = [b.uniform(), b.uniform()];
        assert_ne!([x[1], x[2]], y);
    }
    #[test]
    fn bsdf_sampling_matches_independent_hemisphere_integral() {
        let n = V::new(0., 1., 0.);
        let wo = V::new(0.4, 1., 0.1).unit();
        let m = Material {
            base_color: V::new(0.8, 0.45, 0.2),
            metallic: 0.6,
            roughness: 0.42,
        };
        let nr = 200_000;
        let mut r = Rng::new(54, 0);
        let mut sum_a = V::default();
        let mut sum_b = V::default();
        let mut nulls = 0;
        for _ in 0..nr {
            let z = r.uniform();
            let phi = 2. * PI * r.uniform();
            let q = (1. - z * z).sqrt();
            let wi = V::new(q * phi.cos(), z, q * phi.sin());
            sum_a = sum_a + bsdf(&m, n, wo, wi) * (z * 2. * PI / nr as f32);
            if let Some((wi, pdf)) = sample_bsdf(&m, n, wo, &mut r, MicrofacetSampling::Vndf) {
                sum_b = sum_b + bsdf(&m, n, wo, wi) * (n.dot(wi) / pdf / nr as f32)
            } else {
                nulls += 1
            }
        }
        println!(
            "independent hemisphere {:?}, bsdf {:?}, nulls {}",
            sum_a, sum_b, nulls
        );
        assert!((sum_a - sum_b).len() < 0.012);
        assert!(sum_b.0.iter().all(|x| *x > 0. && *x < 1.));
    }

    #[test]
    fn stratified_groups_cover_exact_cells() {
        for count in [1, 7, 17, 32, 100, 128, 256] {
            let nx = grid_width(count);
            let ny = count / nx;
            for seed in [5, 71, 909] {
                let mut camera = std::collections::HashSet::new();
                let mut light = std::collections::HashSet::new();
                let mut lobe = std::collections::HashSet::new();
                let mut bsdf = std::collections::HashSet::new();
                for i in 0..count {
                    let mut r = Rng::stratified(seed, 314, i, count, nx, false);
                    let s = [
                        r.uniform(),
                        r.uniform(),
                        r.uniform(),
                        r.uniform(),
                        r.uniform(),
                        r.uniform(),
                        r.uniform(),
                    ];
                    assert!(s.iter().all(|v| *v >= 0. && *v < 1.));
                    let cell = |x: f32, y: f32| ((x * nx as f32) as u32, (y * ny as f32) as u32);
                    camera.insert(cell(s[0], s[1]));
                    light.insert(cell(s[2], s[3]));
                    lobe.insert((s[4] * count as f32) as u32);
                    bsdf.insert(cell(s[5], s[6]));
                }
                assert_eq!(camera.len(), count as usize);
                assert_eq!(light.len(), count as usize);
                assert_eq!(lobe.len(), count as usize);
                assert_eq!(bsdf.len(), count as usize);
            }
        }
    }
    #[test]
    fn stratified_integrates_simple_polynomial_across_groups() {
        let n = 128;
        let mut totals = [0f64; 2];
        let runs = 64;
        for seed in 0..runs {
            for sample in 0..n {
                let mut r = Rng::stratified(seed, 17, sample, n, grid_width(n), false);
                let x = r.uniform() as f64;
                let y = r.uniform() as f64;
                let z = r.uniform() as f64;
                totals[0] += x * y;
                totals[1] += x * y * z;
            }
        }
        let denom = (n as f64) * (runs as f64);
        println!(
            "stratified moments xy={} xyz={}",
            totals[0] / denom,
            totals[1] / denom
        );
        assert!((totals[0] / denom - 0.25).abs() < 0.005);
        assert!((totals[1] / denom - 0.125).abs() < 0.005);
    }
    #[test]
    fn vndf_pdf_integral_plus_null_mass() {
        let n = V::new(0., 1., 0.);
        let ns = 120_000;
        for (roughness, nv) in [(0.45, 0.3), (0.72, 0.1), (0.65, 1.)] {
            let m = Material {
                base_color: V::splat(0.7),
                metallic: 1.,
                roughness,
            };
            let wo = V::new((1.0f32 - nv * nv).max(0.0f32).sqrt(), nv, 0.);
            for mode in [MicrofacetSampling::Ndf, MicrofacetSampling::Vndf] {
                let mut mass = 0f64;
                let nz = 512;
                let nphi = 1024;
                for zidx in 0..nz {
                    let z = (zidx as f32 + 0.5) / nz as f32;
                    let rad = (1. - z * z).sqrt();
                    for k in 0..nphi {
                        let phi = 2. * PI * (k as f32 + 0.5) / nphi as f32;
                        let wi = V::new(rad * phi.cos(), z, rad * phi.sin());
                        mass += bsdf_pdf(&m, n, wo, wi, mode) as f64;
                    }
                }
                mass *= 2. * PI as f64 / (nz * nphi) as f64;
                let mut rng = Rng::new(246, 0);
                let valid = (0..ns)
                    .filter(|_| sample_bsdf(&m, n, wo, &mut rng, mode).is_some())
                    .count();
                let p = valid as f64 / ns as f64;
                println!(
                    "PDF valid mass mode={:?} rough={} cos={} integration={} sampled={} null={}",
                    mode,
                    roughness,
                    nv,
                    mass,
                    p,
                    1. - p
                );
                assert!((mass - p).abs() < 0.007);
                assert!(mass > 0. && mass <= 1.002);
            }
        }
    }
    #[test]
    fn grazing_vndf_variance_against_ndf_and_quadrature() {
        let n = V::new(0., 1., 0.);
        let nv = 0.13f32;
        let wo = V::new((1. - nv * nv).sqrt(), nv, 0.);
        let m = Material {
            base_color: V::splat(0.78),
            metallic: 1.,
            roughness: 0.55,
        };
        let mut reference = 0f64;
        let nz = 512;
        let nphi = 1024;
        for i in 0..nz {
            let z = (i as f32 + 0.5) / nz as f32;
            let rr = (1. - z * z).sqrt();
            for k in 0..nphi {
                let ph = 2. * PI * (k as f32 + 0.5) / nphi as f32;
                let w = V::new(rr * ph.cos(), z, rr * ph.sin());
                reference += (bsdf(&m, n, wo, w).0[0] * z) as f64;
            }
        }
        reference *= 2. * PI as f64 / (nz * nphi) as f64;
        let mut variances = vec![];
        let mut nulls = vec![];
        for mode in [MicrofacetSampling::Ndf, MicrofacetSampling::Vndf] {
            let mut sum = 0f64;
            let mut sq = 0f64;
            let ns = 160_000;
            let mut rng = Rng::new(353, 0);
            let mut null = 0;
            for _ in 0..ns {
                let v = if let Some((wi, pdf)) = sample_bsdf(&m, n, wo, &mut rng, mode) {
                    (bsdf(&m, n, wo, wi).0[0] * n.dot(wi) / pdf) as f64
                } else {
                    null += 1;
                    0.
                };
                sum += v;
                sq += v * v;
            }
            let mean = sum / ns as f64;
            let var = sq / ns as f64 - mean * mean;
            println!(
                "grazing {:?}: mean={} reference={} variance={} null={} / {}",
                mode, mean, reference, var, null, ns
            );
            assert!((mean - reference).abs() < 0.012);
            variances.push(var);
            nulls.push(null);
        }
        assert!(variances[1] < variances[0] * 0.5);
        assert!(nulls[1] < nulls[0]);
    }
    #[test]
    fn mis_both_sampling_modes_match_quadrature() {
        let mut j = controlled();
        j.materials[0] = Material {
            base_color: V::splat(0.7),
            metallic: 0.7,
            roughness: 0.45,
        };
        let n = V::new(0., 1., 0.);
        let r = Ray {
            origin: V::new(-0.75, 0.5, 0.),
            dir: V::new(0.75, -0.5, 0.).unit(),
        };
        let wo = -r.dir;
        let ns = 512;
        let l = &j.light;
        let mut ref_sum = 0f64;
        for x in 0..ns {
            for y in 0..ns {
                let point = l.center
                    + l.u * (2. * (x as f32 + 0.5) / ns as f32 - 1.)
                    + l.v * (2. * (y as f32 + 0.5) / ns as f32 - 1.);
                let d2 = point.dot(point);
                let wi = point / d2.sqrt();
                ref_sum += (bsdf(&j.materials[0], n, wo, wi).0[0] * wi.0[1] * wi.0[1] / d2) as f64;
            }
        }
        ref_sum *= 4. / (ns * ns) as f64;
        for mode in [MicrofacetSampling::Ndf, MicrofacetSampling::Vndf] {
            j.microfacet_sampling = mode;
            let (got, _) = estimate(&j, r, 160_000);
            println!(
                "grazing MIS {:?}: estimate={} quadrature={}",
                mode, got.0[0], ref_sum
            );
            assert!((got.0[0] as f64 - ref_sum).abs() / (ref_sum.max(1e-6)) < 0.022);
        }
    }
    #[test]
    fn halton_radical_inverse_is_bijectively_stratified() {
        for base in [2u32, 3, 5, 7] {
            let n = (base * base) as usize;
            let mut counts = vec![0usize; n];
            for index in 0..n as u32 {
                let v = radical_inverse(index, base);
                assert!((0.0..1.0).contains(&v), "base={base} index={index} v={v}");
                // Add tiny epsilon before floor because IEEE-754 (k / 49.0) * 49.0 can be k - 1 ULP.
                let stratum = ((v + 1e-12) * n as f64).floor() as usize;
                assert!(
                    (v - stratum as f64 / n as f64).abs() < 1e-14,
                    "base={base} index={index} v={v} stratum={stratum}"
                );
                counts[stratum] += 1;
            }
            assert!(
                counts.iter().all(|&c| c == 1),
                "base={base} expected 1 sample per stratum, got {counts:?}"
            );
        }
    }
    #[test]
    fn halton_is_deterministic_progressive_and_unit_interval() {
        for seed in [1u64, 42, 9999] {
            let mut prefix = Vec::new();
            for sample in 0..128u32 {
                let mut r = Rng::halton(seed, 77, sample);
                let vals: Vec<f32> = (0..16).map(|_| r.uniform()).collect();
                assert!(vals.iter().all(|v| *v >= 0. && *v < 1.));
                prefix.push(vals);
            }
            // Same seed/pixel/sample must repeat identically regardless of total spp budget.
            for (sample, expected) in prefix.iter().enumerate() {
                let mut r = Rng::halton(seed, 77, sample as u32);
                let actual: Vec<f32> = (0..16).map(|_| r.uniform()).collect();
                assert_eq!(&actual, expected);
            }
        }
    }
    #[test]
    fn halton_high_dim_joint_moments_unbiased() {
        let n = 400u32;
        let runs = 64u64;
        let mut joint_42_43 = 0f64;
        let mut joint_72_73 = 0f64;
        for seed in 0..runs {
            for sample in 0..n {
                let mut r = Rng::halton(seed, 23, sample);
                let vals: Vec<f64> = (0..74).map(|_| r.uniform() as f64).collect();
                joint_42_43 += vals[42] * vals[43];
                joint_72_73 += vals[72] * vals[73];
            }
        }
        let denom = (n as f64) * (runs as f64);
        let e42 = joint_42_43 / denom;
        let e72 = joint_72_73 / denom;
        assert!(
            (e42 - 0.25).abs() < 0.01,
            "dims 42/43 expected ~0.25, got {e42}"
        );
        assert!(
            (e72 - 0.25).abs() < 0.01,
            "dims 72/73 expected ~0.25, got {e72}"
        );
    }
    #[test]
    fn halton_integrates_polynomial_moments_unbiased() {
        let n = 128u32;
        let runs = 64u64;
        let mut totals = [0f64; 3];
        for seed in 0..runs {
            for sample in 0..n {
                let mut r = Rng::halton(seed, 17, sample);
                let x = r.uniform() as f64;
                let y = r.uniform() as f64;
                let z = r.uniform() as f64;
                totals[0] += x;
                totals[1] += x * y;
                totals[2] += x * y * z;
            }
        }
        let denom = (n as f64) * (runs as f64);
        assert!((totals[0] / denom - 0.5).abs() < 0.005);
        assert!((totals[1] / denom - 0.25).abs() < 0.005);
        assert!((totals[2] / denom - 0.125).abs() < 0.005);
    }
    #[test]
    fn halton_deterministic_across_thread_count() {
        let mut j = fixture();
        j.width = 16;
        j.height = 10;
        j.samples = 6;
        j.sampling = Sampling::Halton;
        j.threads = 1;
        let (a, _) = render(&j);
        j.threads = 4;
        let (b, _) = render(&j);
        assert!(
            a.iter()
                .zip(b.iter())
                .all(|(a, b)| a.beauty == b.beauty && a.id == b.id)
        );
    }
    #[test]
    fn multi_light_power_and_uniform_match_quadrature() {
        let mut j = controlled();
        // Bright small key light + three dim large fill lights.
        j.light = Light {
            id: 9,
            center: V::new(-0.8, 2.2, 0.),
            u: V::new(0.25, 0., 0.),
            v: V::new(0., 0., 0.25),
            radiance: V::new(40., 36., 30.),
        };
        j.extra_lights = vec![
            Light {
                id: 10,
                center: V::new(1.5, 2.5, 0.5),
                u: V::new(0.8, 0., 0.),
                v: V::new(0., 0., 0.8),
                radiance: V::new(0.2, 0.2, 0.25),
            },
            Light {
                id: 11,
                center: V::new(0., 2.8, -1.6),
                u: V::new(0.7, 0., 0.),
                v: V::new(0., 0., 0.7),
                radiance: V::new(0.15, 0.18, 0.15),
            },
        ];
        j.validate().unwrap();
        let n = V::new(0., 1., 0.);
        let r = Ray {
            origin: V::new(0., 0.5, 0.),
            dir: -n,
        };
        let mut ref_r = 0f64;
        let ns = 128;
        for l in std::iter::once(&j.light).chain(&j.extra_lights) {
            let mut sum = 0f64;
            let area = 4. * l.u.cross(l.v).len() as f64;
            let ln = l.u.cross(l.v).unit();
            for y in 0..ns {
                for x in 0..ns {
                    let lp = l.center
                        + l.u * (2. * (x as f32 + 0.5) / ns as f32 - 1.)
                        + l.v * (2. * (y as f32 + 0.5) / ns as f32 - 1.);
                    let d2 = lp.dot(lp);
                    let wi = lp / d2.sqrt();
                    let cos_l = ln.dot(-wi).max(0.);
                    let cos_s = wi.0[1].max(0.);
                    sum += (bsdf(&j.materials[0], n, n, wi).0[0] * l.radiance.0[0] * cos_s * cos_l
                        / d2) as f64;
                }
            }
            ref_r += sum * area / (ns * ns) as f64;
        }
        let mut variances = Vec::new();
        for sel in [LightSelection::Uniform, LightSelection::Power] {
            j.light_selection = sel;
            let scene = Scene::new(&j);
            let samples = 60_000u32;
            let mut sum = 0f64;
            let mut sq = 0f64;
            for s in 0..samples {
                let v = shade(
                    &scene,
                    r,
                    &mut Rng::new(777, s as u64),
                    &mut Counters::default(),
                )
                .beauty
                .0[0] as f64;
                sum += v;
                sq += v * v;
            }
            let mean = sum / samples as f64;
            let var = sq / samples as f64 - mean * mean;
            assert!(
                (mean - ref_r).abs() / ref_r < 0.03,
                "{sel:?}: mean={mean} ref={ref_r}"
            );
            variances.push(var);
        }
        assert!(variances[1] < variances[0] * 0.5);
    }
    #[test]
    fn multi_light_zero_power_emitter_excluded_cleanly() {
        let mut j = controlled();
        j.extra_lights = vec![Light {
            id: 10,
            center: V::new(2., 2., 0.),
            u: V::new(0.5, 0., 0.),
            v: V::new(0., 0., 0.5),
            radiance: V::default(),
        }];
        j.light_selection = LightSelection::Power;
        j.validate().unwrap();
        let scene = Scene::new(&j);
        assert_eq!(scene.lights.entries[0].pmf, 1.);
        assert_eq!(scene.lights.entries[1].pmf, 0.);
        for i in 0..100 {
            let (idx, _) = scene.lights.select(i as f32 / 100.);
            assert_eq!(idx, 0);
        }
    }
    #[test]
    fn multi_light_backface_opacity_and_aov_ids() {
        let mut j = controlled();
        j.objects.clear();
        j.width = 2;
        j.height = 1;
        j.samples = 1;
        j.extra_lights = vec![Light {
            id: 12,
            center: V::new(0., 1.5, 0.),
            u: V::new(0.5, 0., 0.),
            v: V::new(0., 0., 0.5),
            radiance: V::splat(3.),
        }];
        j.camera.position = V::new(0., 0.5, 0.);
        j.camera.target = V::new(0., 2., 0.);
        j.camera.up = V::new(0., 0., 1.);
        j.validate().unwrap();
        let (p, _) = render(&j);
        assert!(p.iter().all(|px| px.id == 12));
        assert!(p.iter().all(|px| (px.depth - 1.).abs() < 1e-5));
    }
    #[test]
    fn invalid_extra_light_id_rejected() {
        let mut j = fixture();
        j.extra_lights = vec![Light {
            id: j.light.id,
            center: V::new(1., 3., 0.),
            u: V::new(0.5, 0., 0.),
            v: V::new(0., 0., 0.5),
            radiance: V::splat(2.),
        }];
        assert!(j.validate().is_err());
    }
    #[test]
    fn transparent_film_invariance_across_sampling_and_hdr_background() {
        let mut base = fixture();
        base.width = 24;
        base.height = 16;
        base.samples = 16;
        base.environment = V::new(0.25, 0.35, 0.45);
        let hdr_bg = V::new(12.5, 4.25, 31.75);
        for sampling in [Sampling::Random, Sampling::Stratified, Sampling::Halton] {
            let mut zero_bg = base.clone();
            zero_bg.sampling = sampling;
            zero_bg.transparent_background = true;
            zero_bg.background = V::default();
            let mut with_hdr = zero_bg.clone();
            with_hdr.background = hdr_bg;
            let mut opaque_hdr = with_hdr.clone();
            opaque_hdr.transparent_background = false;
            let (a, _) = render(&zero_bg);
            let (b, _) = render(&with_hdr);
            let (o, _) = render(&opaque_hdr);
            assert!(a.iter().any(|p| p.alpha > 0. && p.alpha < 1.));
            assert!(a.iter().any(|p| p.alpha == 0.));
            for ((t0, t1), op) in a.iter().zip(b.iter()).zip(o.iter()) {
                assert_eq!(t0, t1, "{sampling:?}: transparent film leaked background");
                assert_eq!(t0.coverage, op.coverage);
                assert_eq!(t0.alpha, t0.coverage);
                assert_eq!(op.alpha, 1.);
                assert_eq!(t0.rectangle_radiance, op.rectangle_radiance);
                assert_eq!(t0.environment_radiance, op.environment_radiance);
                if t0.alpha == 0. {
                    assert_eq!(t0.beauty, V::default());
                }
                assert!(
                    (op.beauty - t0.beauty - hdr_bg * (1. - t0.coverage)).len() < 1e-4,
                    "{sampling:?}: opaque parity residual too large"
                );
            }
        }
    }
    #[test]
    fn transparent_film_parity_with_multi_light_power_selection() {
        let mut j = fixture();
        j.width = 24;
        j.height = 16;
        j.samples = 16;
        j.sampling = Sampling::Halton;
        j.light_selection = LightSelection::Power;
        j.extra_lights = vec![Light {
            id: 20,
            center: V::new(2.0, 3.6, 0.6),
            u: V::new(0.6, 0., 0.),
            v: V::new(0., 0., 0.6),
            radiance: V::new(8.0, 5.0, 2.5),
        }];
        j.environment = V::new(0.2, 0.3, 0.4);
        j.background = V::new(0.11, 0.17, 0.23);
        j.transparent_background = true;
        let (t, _) = render(&j);
        j.transparent_background = false;
        let (o, _) = render(&j);
        assert!(
            t.iter()
                .any(|p| p.beauty.0.iter().any(|&v| v > 1.0 && v.is_finite())),
            "expected un-clamped HDR scene-linear radiance"
        );
        for (tp, op) in t.iter().zip(o.iter()) {
            assert_eq!(tp.coverage, op.coverage);
            assert_eq!(tp.rectangle_radiance, op.rectangle_radiance);
            assert_eq!(tp.environment_radiance, op.environment_radiance);
            assert!((tp.beauty - tp.rectangle_radiance - tp.environment_radiance).len() < 1e-5);
            assert!((op.beauty - tp.beauty - j.background * (1. - tp.coverage)).len() < 1e-5);
        }
    }
    #[test]
    fn pass_selection_validation_and_rejection() {
        let mut j = fixture();
        j.passes = None;
        assert_eq!(j.prepare().unwrap().passes(), &Pass::DEFAULT);
        assert_eq!(Pass::DEFAULT.len(), 10);
        assert_eq!(Pass::ALL.len(), 15);
        j.passes = Some(vec![
            "direct_diffuse".into(),
            "indirect_diffuse".into(),
            "direct_specular".into(),
            "indirect_specular".into(),
            "emission".into(),
        ]);
        assert_eq!(
            j.prepare().unwrap().passes(),
            &[
                Pass::DirectDiffuse,
                Pass::IndirectDiffuse,
                Pass::DirectSpecular,
                Pass::IndirectSpecular,
                Pass::Emission,
            ]
        );
        j.passes = Some(vec!["beauty_rgba".into(), "coverage".into()]);
        assert_eq!(
            j.prepare().unwrap().passes(),
            &[Pass::BeautyRgba, Pass::Coverage]
        );
        j.passes = Some(vec![]);
        assert!(j.prepare().is_err());
        j.passes = Some(vec!["beauty".into(), "beauty".into()]);
        assert!(j.prepare().is_err());
        for unsupported in [
            "cryptomatte",
            "motion_vectors",
            "deep",
            "transmission",
            "subsurface",
            "volume",
            "shadow_catcher",
            "light_groups",
        ] {
            j.passes = Some(vec![unsupported.into()]);
            let err = j.prepare().err().unwrap();
            assert!(err.contains(unsupported), "{err}");
            assert!(err.contains("unsupported"), "{err}");
        }
        j.passes = Some(vec!["not_a_pass".into()]);
        let err = j.prepare().err().unwrap();
        assert!(err.contains("not_a_pass"), "{err}");
        assert!(err.contains("unknown"), "{err}");
    }

    #[test]
    fn lobe_aovs_reconstruct_beauty_and_partition_rectangle_radiance() {
        let max_err = |a: V, b: V| {
            (a.0[0] - b.0[0])
                .abs()
                .max((a.0[1] - b.0[1]).abs())
                .max((a.0[2] - b.0[2]).abs())
        };
        let mut base = fixture();
        base.width = 24;
        base.height = 16;
        base.samples = 16;
        base.environment = V::new(0.18, 0.24, 0.32);
        base.background = V::new(0.08, 0.14, 0.22);
        base.max_bounces = 3;
        // Include a visible front-facing emitter, a multi-light setup, and both opaque/transparent film.
        for (name, multi, transparent, sel) in [
            ("single_opaque", false, false, LightSelection::Uniform),
            ("single_transparent", false, true, LightSelection::Uniform),
            ("multi_power_opaque", true, false, LightSelection::Power),
            (
                "multi_uniform_transparent",
                true,
                true,
                LightSelection::Uniform,
            ),
        ] {
            let mut j = base.clone();
            j.transparent_background = transparent;
            j.light_selection = sel;
            if multi {
                j.sampling = Sampling::Halton;
                j.extra_lights = vec![
                    Light {
                        id: 20,
                        center: V::new(2.0, 3.6, 0.6),
                        u: V::new(0.6, 0., 0.),
                        v: V::new(0., 0., 0.6),
                        radiance: V::new(6.0, 4.0, 2.0),
                    },
                    // Visible directly in front of the camera facing back toward it.
                    Light {
                        id: 21,
                        center: V::new(-0.9, 1.3, -1.2),
                        u: V::new(0.4, 0., 0.),
                        v: V::new(0., 0.4, 0.),
                        radiance: V::new(2.5, 1.5, 3.0),
                    },
                ];
            } else {
                j.extra_lights = vec![Light {
                    id: 21,
                    center: V::new(-0.9, 1.3, -1.2),
                    u: V::new(0.4, 0., 0.),
                    v: V::new(0., 0.4, 0.),
                    radiance: V::new(2.5, 1.5, 3.0),
                }];
            }
            j.validate().unwrap();
            let (pixels, _) = render(&j);
            let mut max_beauty_residual = 0f32;
            let mut max_rect_residual = 0f32;
            for p in &pixels {
                let lobe_sum = p.direct_diffuse
                    + p.indirect_diffuse
                    + p.direct_specular
                    + p.indirect_specular
                    + p.emission;
                let bg = if transparent {
                    V::default()
                } else {
                    j.background * (1. - p.coverage)
                };
                let reconstructed = lobe_sum + p.environment_radiance + bg;
                max_rect_residual = max_rect_residual.max(max_err(lobe_sum, p.rectangle_radiance));
                max_beauty_residual = max_beauty_residual.max(max_err(reconstructed, p.beauty));
                assert!(lobe_sum.finite());
                assert!(p.direct_diffuse.0.iter().all(|&v| v >= 0.));
                assert!(p.indirect_diffuse.0.iter().all(|&v| v >= 0.));
                assert!(p.direct_specular.0.iter().all(|&v| v >= 0.));
                assert!(p.indirect_specular.0.iter().all(|&v| v >= 0.));
                assert!(p.emission.0.iter().all(|&v| v >= 0.));
            }
            assert!(
                max_rect_residual < 1e-4,
                "{name}: max rectangle_radiance residual {max_rect_residual}"
            );
            assert!(
                max_beauty_residual < 1e-4,
                "{name}: max beauty residual {max_beauty_residual}"
            );
            assert!(
                pixels.iter().any(|p| p.direct_diffuse.len() > 0.),
                "{name}: expected non-zero direct_diffuse"
            );
            assert!(
                pixels.iter().any(|p| p.direct_specular.len() > 0.),
                "{name}: expected non-zero direct_specular"
            );
            assert!(
                pixels.iter().any(|p| p.indirect_diffuse.len() > 0.),
                "{name}: expected non-zero indirect_diffuse"
            );
            assert!(
                pixels.iter().any(|p| p.indirect_specular.len() > 0.),
                "{name}: expected non-zero indirect_specular"
            );
            assert!(
                pixels.iter().any(|p| p.emission.len() > 0.),
                "{name}: expected non-zero emission"
            );
            assert!(
                pixels.iter().any(|p| p.environment_radiance.len() > 0.),
                "{name}: expected non-zero environment_radiance"
            );
        }
    }

    #[test]
    fn lobe_aovs_respect_zero_diffuse_direct_only_and_black_albedo() {
        let mut j = controlled();
        j.width = 8;
        j.height = 8;
        j.samples = 8;
        j.max_bounces = 1;
        j.materials = vec![Material {
            base_color: V::new(0.8, 0.5, 0.3),
            metallic: 1.,
            roughness: 0.35,
        }];
        let (metal_px, _) = render(&j);
        for p in &metal_px {
            assert_eq!(p.direct_diffuse, V::default());
            assert_eq!(p.indirect_diffuse, V::default());
            assert_eq!(p.indirect_specular, V::default());
        }
        // Pure black albedo must remain finite with exact zero diffuse and no albedo division.
        j.materials = vec![Material {
            base_color: V::default(),
            metallic: 0.,
            roughness: 0.5,
        }];
        j.max_bounces = 2;
        let (black_px, _) = render(&j);
        for p in &black_px {
            assert!(p.beauty.finite());
            assert_eq!(p.direct_diffuse, V::default());
            assert_eq!(p.indirect_diffuse, V::default());
            let lobe_sum = p.direct_diffuse
                + p.indirect_diffuse
                + p.direct_specular
                + p.indirect_specular
                + p.emission;
            assert!((lobe_sum + p.environment_radiance - p.beauty).len() < 1e-5);
        }
    }

    #[test]
    fn high_radiance_and_full_coverage_preserve_numerical_accuracy() {
        // High finite radiance must attenuate through throughput/BSDF before multiplying by light weight.
        let mut high = controlled();
        high.width = 4;
        high.height = 4;
        high.samples = 1;
        high.max_bounces = 1;
        high.camera.position = V::new(0., 0.5, 0.);
        high.camera.target = V::new(0., 0., 0.);
        high.camera.up = V::new(0., 0., -1.);
        high.materials = vec![Material {
            base_color: V::splat(0.1),
            metallic: 0.,
            roughness: 1.,
        }];
        high.environment = V::default();
        high.background = V::default();
        high.objects = vec![Object {
            id: 1,
            material: 0,
            shape: Shape::Quad {
                center: V::new(0., 0., 0.),
                u: V::new(5., 0., 0.),
                v: V::new(0., 0., 5.),
            },
        }];
        high.light = Light {
            id: 2,
            center: V::new(0., 2., 0.),
            u: V::new(2., 0., 0.),
            v: V::new(0., 0., 2.),
            radiance: V::splat(3e38),
        };
        high.extra_lights = vec![];
        high.sampling = Sampling::Random;
        high.microfacet_sampling = MicrofacetSampling::Vndf;
        high.seed = 125;
        let scene = Scene::new(&high);
        let ray = Ray {
            origin: V::new(0., 0.5, 0.),
            dir: V::new(0., -1., 0.),
        };
        let mut rng = Rng::new(125, 0);
        let sample = shade(&scene, ray, &mut rng, &mut Counters::default());
        assert!(
            sample.beauty.finite(),
            "beauty overflowed: {:?}",
            sample.beauty
        );
        assert!(
            sample.direct_diffuse.finite(),
            "direct_diffuse overflowed: {:?}",
            sample.direct_diffuse
        );
        assert!(sample.beauty.len() > 0.);

        // Scalar division preserves exact full coverage for sample counts like 41.
        let mut cov = controlled();
        cov.width = 1;
        cov.height = 1;
        cov.samples = 41;
        cov.max_bounces = 0;
        cov.transparent_background = true;
        cov.camera.position = V::new(0., 0.5, 0.);
        cov.camera.target = V::new(0., 0., 0.);
        cov.camera.up = V::new(0., 0., -1.);
        cov.objects = vec![Object {
            id: 1,
            material: 0,
            shape: Shape::Quad {
                center: V::new(0., 0., 0.),
                u: V::new(5., 0., 0.),
                v: V::new(0., 0., 5.),
            },
        }];
        let (px, _) = render(&cov);
        assert_eq!(px[0].coverage, 1.0);
        assert_eq!(px[0].alpha, 1.0);
    }
}
