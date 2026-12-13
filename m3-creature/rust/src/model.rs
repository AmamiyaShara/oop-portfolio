use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default)]
pub struct V {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl V {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    pub fn mix(self, b: Self, t: f32) -> Self {
        Self::new(
            mix(self.x, b.x, t),
            mix(self.y, b.y, t),
            mix(self.z, b.z, t),
        )
    }
    pub fn distance(self, b: Self) -> f32 {
        ((self.x - b.x).powi(2) + (self.y - b.y).powi(2) + (self.z - b.z).powi(2)).sqrt()
    }
    pub fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
    pub fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
    pub fn scale(self, amount: f32) -> Self {
        Self::new(self.x * amount, self.y * amount, self.z * amount)
    }
    pub fn magnitude(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    pub fn normalized(self) -> Self {
        let magnitude = self.magnitude();
        if magnitude <= f32::EPSILON {
            Self::default()
        } else {
            self.scale(1. / magnitude)
        }
    }
    pub fn limited(self, maximum: f32) -> Self {
        let magnitude = self.magnitude();
        if magnitude > maximum && magnitude > f32::EPSILON {
            self.scale(maximum / magnitude)
        } else {
            self
        }
    }
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn random01(seed: u32, key: u32) -> f32 {
    let mut n = seed ^ key.wrapping_mul(0x9E3779B9);
    n ^= n >> 16;
    n = n.wrapping_mul(0x7FEB352D);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846CA68B);
    n ^= n >> 16;
    n as f32 / u32::MAX as f32
}
#[derive(Clone, Copy)]
pub struct Habitat {
    pub p: V,
    pub kind: u32,
}
pub const HABITATS: [Habitat; 4] = [
    Habitat {
        p: V::new(-230., -180., 95.),
        kind: 0,
    },
    Habitat {
        p: V::new(80., -100., -10.),
        kind: 0,
    },
    Habitat {
        p: V::new(-95., -72., -195.),
        kind: 1,
    },
    Habitat {
        p: V::new(245., -117., -170.),
        kind: 2,
    },
];
pub const CRACKS: [V; 4] = [
    V::new(-265., -1., 236.),
    V::new(105., -1., 215.),
    V::new(-50., -1., -38.),
    V::new(275., -1., 12.),
];
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Soil,
    Emerging,
    Hook,
    Drifting,
    Attaching,
    Juvenile,
    Adult,
    Reproduce,
    Withering,
    Falling,
    Dead,
}
impl Phase {
    pub fn name(self) -> &'static str {
        match self {
            Self::Soil => "soil",
            Self::Emerging => "emerging",
            Self::Hook => "hook",
            Self::Drifting => "drifting",
            Self::Attaching => "attaching",
            Self::Juvenile => "juvenile",
            Self::Adult => "adult",
            Self::Reproduce => "reproduce",
            Self::Withering => "withering",
            Self::Falling => "falling",
            Self::Dead => "dead",
        }
    }
}
#[derive(Clone)]
pub struct Seed {
    pub id: u32,
    pub generation: u32,
    pub cycle: u32,
    pub base: f32,
    pub gene_sail: f32,
    pub gene_wind: f32,
    pub gene_pigment: f32,
    pub phase: Phase,
    pub p: V,
    pub start: V,
    pub crack: V,
    pub anchor: V,
    pub velocity: V,
    pub habitat: Option<usize>,
    pub timer: f32,
    pub travel: f32,
    pub nights: u32,
    pub days: u32,
    pub maturity: f32,
    pub growth: f32,
    pub wilt: f32,
    pub hooks: [f32; 3],
    pub wings: f32,
    pub spin: f32,
    pub armed: bool,
    pub seen_day: bool,
    pub released: bool,
    pub offspring: u32,
}
impl Seed {
    pub fn new(id: u32, generation: u32, base: f32, crack: V) -> Self {
        Self {
            id,
            generation,
            cycle: 1,
            base,
            gene_sail: 1.,
            gene_wind: 1.,
            gene_pigment: 0.,
            phase: Phase::Soil,
            p: crack,
            start: crack,
            crack,
            anchor: crack,
            velocity: V::default(),
            habitat: None,
            timer: 0.,
            travel: 0.,
            nights: 0,
            days: 0,
            maturity: 0.,
            growth: 0.,
            wilt: 0.,
            hooks: [0.; 3],
            wings: 0.,
            spin: 0.,
            armed: false,
            seen_day: false,
            released: false,
            offspring: 0,
        }
    }
    pub fn size(&self) -> f32 {
        self.base * 0.90_f32.powi((self.cycle - 1) as i32)
    }
    pub fn body_size(&self) -> f32 {
        self.size()
            * if matches!(
                self.phase,
                Phase::Soil | Phase::Emerging | Phase::Hook | Phase::Drifting | Phase::Attaching
            ) {
                0.38
            } else if self.phase == Phase::Juvenile {
                mix(0.38, 1., self.maturity)
            } else {
                1.
            }
    }
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.timer = 0.;
        self.start = self.p;
        if phase == Phase::Drifting {
            self.travel = 0.;
            self.velocity = V::default();
        }
    }
    fn night(&mut self, light: f32) -> bool {
        if light < 0.18 && self.seen_day {
            self.armed = true;
        }
        if light > 0.45 {
            self.seen_day = true;
            if self.armed {
                self.armed = false;
                return true;
            }
        }
        false
    }
    pub fn floating_position(&self, wind: f32, time: f32) -> V {
        V::new(
            self.anchor.x + (time * 1.5 + self.id as f32).sin() * wind * 2.,
            self.anchor.y - 12. - smooth(wind) * 18.,
            self.anchor.z + 35. + smooth(wind) * 58.,
        )
    }
    pub fn update(&mut self, dt: f32, light: f32, wind: f32, time: f32) -> bool {
        self.timer += dt;
        self.spin += dt * wind * 0.9;
        match self.phase {
            Phase::Soil => {
                if self.timer >= 3. && light >= 0.45 {
                    self.enter(Phase::Emerging);
                }
            }
            Phase::Emerging => {
                if light >= 0.45 {
                    self.p = self.crack.mix(
                        V::new(self.crack.x, -4., self.crack.z),
                        smooth(self.timer / 5.),
                    );
                } else {
                    self.timer = (self.timer - dt).max(0.);
                }
                if self.timer >= 5. && light >= 0.45 {
                    self.enter(Phase::Hook);
                }
            }
            Phase::Hook => {
                self.hooks[0] = (self.timer / 4.).min(1.);
                if self.hooks[0] >= 1. && wind > 0.20 / self.gene_wind {
                    self.enter(Phase::Drifting);
                }
            }
            Phase::Drifting => {
                if wind < 0.12 {
                    self.timer = (self.timer - dt).max(0.);
                    return false;
                }
                let target = if self.habitat.is_some() {
                    self.floating_position(wind, time)
                } else {
                    V::new(self.start.x + 950., -130., self.start.z + 150.)
                };

                // Reynolds-style seek/arrive steering: compare the desired velocity
                // with the current velocity, then limit the steering force.
                let offset = target.sub(self.p);
                let distance = offset.magnitude();
                let max_speed = (28. + wind * 92.) * self.gene_wind;
                let desired_speed = max_speed * (distance / 110.).clamp(0.22, 1.);
                let desired_velocity = offset.normalized().scale(desired_speed);
                let steering = desired_velocity
                    .sub(self.velocity)
                    .limited(45. + wind * 55.);
                self.velocity = self
                    .velocity
                    .add(steering.scale(dt))
                    .add(V::new(wind * 4. * dt, (time * 1.7 + self.id as f32).sin() * wind * dt, 0.))
                    .limited(max_speed);
                self.p = self.p.add(self.velocity.scale(dt));
                self.travel = (1. - distance / self.start.distance(target).max(1.)).clamp(0., 1.);

                if distance < 7. || self.timer > 14. {
                    if self.habitat.is_some() {
                        self.p = target;
                        self.velocity = V::default();
                        self.enter(Phase::Attaching);
                    } else {
                        self.enter(Phase::Dead);
                    }
                }
            }
            Phase::Attaching => {
                self.p = self.floating_position(wind, time);
                if self.timer >= 2. {
                    self.enter(Phase::Juvenile);
                    self.seen_day = light > 0.45;
                    self.armed = false;
                }
            }
            Phase::Juvenile => {
                self.p = self.floating_position(wind, time);
                if self.night(light) {
                    self.nights = (self.nights + 1).min(3);
                }
                self.maturity = (self.maturity + dt * 0.12).min(self.nights as f32 / 3.);
                self.hooks = [
                    1.,
                    (self.maturity * 3.).min(1.),
                    (self.maturity * 3.).min(1.),
                ];
                self.wings = ((self.maturity - 1. / 3.) * 3.).clamp(0., 1.);
                self.growth = 0.;
                self.wilt = 0.;
                if self.nights == 3 && self.maturity >= 1. {
                    self.enter(Phase::Adult);
                    self.armed = false;
                    self.seen_day = light > 0.45;
                }
            }
            Phase::Adult => {
                self.p = self.floating_position(wind, time);
                if light >= 0.45 {
                    self.growth = (self.growth + dt * (0.08 + light * 0.08)).min(1.);
                    self.wilt = (self.wilt - dt * 0.8).max(0.);
                } else {
                    self.growth = (self.growth - dt * 0.18).max(0.);
                    self.wilt = (self.wilt + dt * 0.5).min(1.);
                }
                if self.night(light) {
                    self.days = (self.days + 1).min(7);
                }
                if self.days == 7 {
                    self.enter(Phase::Reproduce);
                }
            }
            Phase::Reproduce => {
                self.p = self.floating_position(wind, time);
                if light < 0.45 {
                    self.growth = (self.growth - dt * 0.18).max(0.);
                    self.wilt = (self.wilt + dt * 0.5).min(1.);
                }
                if wind >= 0.25 && !self.released {
                    self.released = true;
                    self.hooks = [1., 0., 0.];
                    return true;
                }
                if self.released && self.timer > 5. {
                    self.enter(Phase::Withering);
                }
            }
            Phase::Withering => {
                self.growth = (self.growth - dt * 0.25).max(0.);
                self.wilt = (self.wilt + dt * 0.35).min(1.);
                self.wings = (self.wings - dt * 0.15).max(0.);
                if self.timer >= 5. {
                    self.habitat = None;
                    self.enter(Phase::Falling);
                }
            }
            Phase::Falling => {
                self.hooks = self.hooks.map(|h| (h - dt).max(0.));
                self.p = self.start.mix(self.crack, smooth(self.timer / 4.));
                if self.timer >= 4. {
                    if self.cycle >= 7 {
                        self.enter(Phase::Dead);
                    } else {
                        self.cycle += 1;
                        self.enter(Phase::Soil);
                        self.nights = 0;
                        self.days = 0;
                        self.maturity = 0.;
                        self.wings = 0.;
                        self.growth = 0.;
                        self.wilt = 0.;
                        self.hooks = [0.; 3];
                        self.armed = false;
                        self.seen_day = false;
                        self.released = false;
                    }
                }
            }
            Phase::Dead => {}
        }
        false
    }
}
pub struct World {
    pub seeds: Vec<Seed>,
    pub next_id: u32,
    pub time: f32,
    pub wind: f32,
    pub light: f32,
    pub fan: f32,
    pub visual_seed: u32,
    pub population_mode: bool,
    pub low_quality: bool,
    pub total_births: u32,
    pub total_deaths: u32,
}
impl Default for World {
    fn default() -> Self {
        Self {
            seeds: vec![Seed::new(1, 0, 1., CRACKS[0])],
            next_id: 2,
            time: 0.,
            wind: 0.35,
            light: 0.72,
            fan: 0.,
            visual_seed: 1,
            population_mode: false,
            low_quality: false,
            total_births: 1,
            total_deaths: 0,
        }
    }
}
impl World {
    pub fn populate(&mut self) {
        self.population_mode = true;
        self.seeds.clear();
        for (habitat, count) in [8_u32, 8, 8, 6].iter().enumerate() {
            for j in 0..*count {
                let id = self.seeds.len() as u32 + 1;
                let r = |key| random01(self.visual_seed, id.wrapping_mul(97) ^ key);
                let mut seed = Seed::new(id, 0, 0.67 + r(1) * 0.27, CRACKS[habitat]);
                seed.gene_sail = 0.72 + r(2) * 0.56;
                seed.gene_wind = 0.78 + r(3) * 0.44;
                seed.gene_pigment = r(4) * 2. - 1.;
                seed.phase = if id % 6 == 0 { Phase::Juvenile } else { Phase::Adult };
                seed.nights = if seed.phase == Phase::Adult { 3 } else { 2 };
                seed.maturity = if seed.phase == Phase::Adult { 1. } else { 0.68 };
                seed.wings = if seed.phase == Phase::Adult { 1. } else { 0.35 };
                seed.hooks = [1.; 3];
                seed.days = (r(5) * 5.) as u32;
                seed.growth = if seed.phase == Phase::Adult { 0.35 + r(6) * 0.65 } else { 0. };
                seed.habitat = Some(habitat);
                let t = (j as f32 + 0.5 + (r(7) - 0.5) * 0.3) / *count as f32;
                seed.anchor = anchor_at(HABITATS[habitat], t);
                seed.p = seed.floating_position(self.wind, self.time);
                seed.seen_day = true;
                self.seeds.push(seed);
            }
        }
        self.next_id = self.seeds.len() as u32 + 1;
        self.total_births = self.seeds.len() as u32;
        self.total_deaths = 0;
    }
    pub fn find_anchor(&self, seed: &Seed) -> Option<(usize, V)> {
        let mut best = None;
        let mut score = f32::MAX;
        for (index, h) in HABITATS.iter().enumerate() {
            // Search actual frame perimeter. Clearance reserves the fully grown wing envelope.
            for n in 0..120 {
                let t = n as f32 / 120.;
                let a = anchor_at(*h, t);
                let radius = 22. * seed.size() + 3.;
                if self.seeds.iter().any(|s| {
                    s.id != seed.id
                        && s.habitat == Some(index)
                        && s.phase != Phase::Dead
                        && s.anchor.distance(a) < radius + 22. * s.size() + 3.
                }) {
                    continue;
                }
                // Nearby free points compete, so repeated births do not form a grid.
                let key = seed.id.wrapping_mul(7919) ^ (index as u32 * 1217 + n);
                let candidate = seed.p.distance(a) + random01(self.visual_seed, key) * 72.;
                if candidate < score {
                    score = candidate;
                    best = Some((index, a));
                }
            }
        }
        best
    }
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.fan += dt * self.wind * 9.;
        let mut births = Vec::new();
        let initial_count = self.seeds.iter().filter(|s| s.phase != Phase::Dead).count();
        let drifting: Vec<(u32, V, V)> = if self.population_mode {
            self.seeds.iter().filter(|s| s.phase == Phase::Drifting)
                .map(|s| (s.id, s.p, s.velocity)).collect()
        } else { Vec::new() };
        for s in &mut self.seeds {
            let was_alive = s.phase != Phase::Dead;
            if self.population_mode && s.phase == Phase::Drifting {
                s.velocity = s.velocity.add(flock_force(s, &drifting).scale(dt));
            }
            let reproduced = s.update(dt, self.light, self.wind, self.time);
            if was_alive && s.phase == Phase::Dead { self.total_deaths += 1; }
            if reproduced {
                if self.population_mode && initial_count + births.len() >= 120 { continue; }
                for i in 0..2 {
                    let mut child =
                        Seed::new(self.next_id, s.generation + 1, s.size() * 0.78, s.crack);
                    self.next_id += 1;
                    child.phase = Phase::Drifting;
                    let variation = |key| random01(self.visual_seed, child.id.wrapping_mul(71) ^ key) - 0.5;
                    child.base *= 1. + variation(11) * 0.10;
                    child.gene_sail = (s.gene_sail + variation(12) * 0.12).clamp(0.65, 1.35);
                    child.gene_wind = (s.gene_wind + variation(13) * 0.10).clamp(0.7, 1.3);
                    child.gene_pigment = (s.gene_pigment + variation(14) * 0.18).clamp(-1., 1.);
                    let drift = random01(self.visual_seed, child.id * 17) - 0.5;
                    child.p = V::new(s.p.x + drift * 18., s.p.y - 4. * i as f32, s.p.z + drift * 12.);
                    child.start = child.p;
                    child.velocity = s.velocity.scale(0.35).add(V::new(10. + drift * 8., -3., drift * 16.));
                    child.hooks = [1., 0., 0.];
                    births.push(child);
                }
                s.offspring += 2;
                self.total_births += 2;
            }
        }
        self.seeds.extend(births);
        for i in 0..self.seeds.len() {
            if self.seeds[i].phase == Phase::Drifting
                && self.seeds[i].habitat.is_none()
                && self.seeds[i].timer < 0.1
            {
                if let Some((h, a)) = self.find_anchor(&self.seeds[i]) {
                    self.seeds[i].habitat = Some(h);
                    self.seeds[i].anchor = a;
                    self.seeds[i].crack = CRACKS[h];
                }
            }
        }
        // Departed seeds no longer occupy a frame or consume update/render work.
        if self.population_mode && self.seeds.len() > 180 {
            self.seeds.retain(|s| s.phase != Phase::Dead);
        } else if self.seeds.len() > 512 {
            self.seeds.retain(|s| s.phase != Phase::Dead || s.id == 1);
        }
    }
}
fn flock_force(seed: &Seed, neighbors: &[(u32, V, V)]) -> V {
    let mut separate = V::default();
    let mut align = V::default();
    let mut gather = V::default();
    let mut count = 0.;
    for (id, p, velocity) in neighbors {
        if *id == seed.id { continue; }
        let d = seed.p.distance(*p);
        if d > 0.1 && d < 105. {
            count += 1.;
            separate = separate.add(seed.p.sub(*p).scale(1. / (d * d).max(1.)));
            align = align.add(*velocity);
            gather = gather.add(*p);
        }
    }
    if count == 0. { return V::default(); }
    let separation = separate.normalized().scale(24.);
    let alignment = align.scale(1. / count).sub(seed.velocity).limited(11.);
    let cohesion = gather.scale(1. / count).sub(seed.p).normalized().scale(5.);
    separation.add(alignment).add(cohesion).limited(32.)
}
pub fn anchor_at(h: Habitat, t: f32) -> V {
    if h.kind == 0 {
        return V::new(
            h.p.x + (t * TAU).cos() * 76.,
            h.p.y + (t * TAU).sin() * 76.,
            h.p.z + 14.,
        );
    }
    let (w, height, z) = if h.kind == 1 {
        (74., 50., h.p.z + 33.)
    } else {
        (56., 21., h.p.z + 65.)
    };
    let p = t * 4.;
    let (x, y) = if p < 1. {
        (mix(-w, w, p), -height)
    } else if p < 2. {
        (w, mix(-height, height, p - 1.))
    } else if p < 3. {
        (mix(w, -w, p - 2.), height)
    } else {
        (-w, mix(height, -height, p - 3.))
    };
    V::new(h.p.x + x, h.p.y + y, z)
}
pub fn preview(cycle: u32, stage: u32, day: u32) -> Seed {
    let mut s = Seed::new(999, 0, 1., CRACKS[0]);
    s.cycle = cycle.clamp(1, 7);
    s.habitat = Some(0);
    s.anchor = anchor_at(HABITATS[0], 0.62);
    s.phase = Phase::Adult;
    s.maturity = 1.;
    s.nights = 3;
    s.wings = 1.;
    s.hooks = [1.; 3];
    s.days = day.clamp(1, 7) - 1;
    s.p = s.floating_position(0.5, 0.);
    if stage < 8 {
        s.days = 0;
        s.nights = 0;
    }
    match stage {
        0 => {
            s.phase = Phase::Soil;
            s.p = s.crack;
            s.habitat = None;
            s.hooks = [0.; 3];
            s.wings = 0.;
        }
        1 => {
            s.phase = Phase::Emerging;
            s.p = V::new(s.crack.x, -4., s.crack.z);
            s.habitat = None;
            s.hooks = [0.; 3];
            s.wings = 0.;
        }
        2 => {
            s.phase = Phase::Hook;
            s.p = V::new(s.crack.x, -4., s.crack.z);
            s.habitat = None;
            s.hooks = [1., 0., 0.];
            s.wings = 0.;
        }
        3 => {
            s.phase = Phase::Drifting;
            s.p = V::new(-275., -65., 210.);
            s.hooks = [1., 0., 0.];
            s.wings = 0.;
        }
        4 => {
            s.phase = Phase::Attaching;
            s.hooks = [1., 0., 0.];
            s.wings = 0.;
        }
        5..=7 => {
            s.phase = Phase::Juvenile;
            s.nights = stage - 5;
            s.maturity = (stage - 4) as f32 / 3. - 0.05;
            s.wings = ((s.maturity - 1. / 3.) * 3.).clamp(0., 1.);
            s.hooks = [1., (s.maturity * 3.).min(1.), (s.maturity * 3.).min(1.)];
        }
        8 => s.growth = 0.28,
        9 => s.growth = 0.55,
        10 => s.growth = 1.,
        11 => {
            s.growth = 0.40;
            s.wilt = 0.85;
        }
        12 => {
            s.phase = Phase::Reproduce;
            s.days = 7;
            s.growth = 0.8;
            s.hooks = [1., 0., 0.];
        }
        13 => {
            s.phase = Phase::Withering;
            s.days = 7;
            s.growth = 0.2;
            s.wilt = 1.;
            s.wings = 0.25;
        }
        14 => {
            s.phase = Phase::Falling;
            s.days = 7;
            s.p = s.p.mix(s.crack, 0.65);
            s.wilt = 1.;
            s.wings = 0.1;
            s.hooks = [0.; 3];
        }
        _ => {
            s.phase = if cycle >= 7 { Phase::Dead } else { Phase::Soil };
            if cycle < 7 {
                s.cycle += 1;
            }
            s.days = 0;
            s.nights = 0;
            s.p = s.crack;
            s.wings = 0.;
            s.hooks = [0.; 3];
            s.habitat = None;
        }
    }
    s
}
