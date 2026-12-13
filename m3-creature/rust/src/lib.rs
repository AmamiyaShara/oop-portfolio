mod model;
mod render;
use model::*;
use render::{camera, Draw};
use std::cell::RefCell;
use std::fmt::Write;
struct App {
    world: World,
    draw: Draw,
    json: String,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    pan_x: f32,
    pan_y: f32,
    pan_scale: f32,
    pan_limit: f32,
    last_focus: u32,
    demo: Option<Seed>,
    demo_stage: i32,
    demo_cycle: u32,
    demo_day: u32,
    demo_time: f32,
    selected: u32,
    eye: V,
}
impl Default for App {
    fn default() -> Self {
        Self {
            world: World::default(),
            draw: Draw::new(),
            json: String::new(),
            yaw: -0.15,
            pitch: -0.22,
            zoom: 1.,
            pan_x: 0.,
            pan_y: 0.,
            pan_scale: 0.9,
            pan_limit: 160.,
            last_focus: 0,
            demo: None,
            demo_stage: -1,
            demo_cycle: 1,
            demo_day: 1,
            demo_time: 0.,
            selected: 1,
            eye: V::default(),
        }
    }
}
thread_local! {static APP:RefCell<App>=RefCell::new(App::default());}

#[no_mangle]
pub extern "C" fn reset() {
    APP.with(|a| *a.borrow_mut() = App::default());
}
#[no_mangle]
pub extern "C" fn orbit(dx: f32, dy: f32) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.yaw = (a.yaw - dx * 0.008).clamp(-0.56, 0.56);
        a.pitch = (a.pitch + dy * 0.006).clamp(-0.58, -0.12);
    });
}
#[no_mangle]
pub extern "C" fn zoom(delta: f32) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.zoom = (a.zoom * (delta.clamp(-400., 400.) * 0.001).exp()).clamp(0.72, 1.35);
    });
}
#[no_mangle]
pub extern "C" fn pan(dx: f32, dy: f32) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.pan_x = (a.pan_x - dx.clamp(-200., 200.) * a.pan_scale).clamp(-a.pan_limit, a.pan_limit);
        a.pan_y = (a.pan_y - dy.clamp(-200., 200.) * a.pan_scale).clamp(-a.pan_limit, a.pan_limit);
    });
}
#[no_mangle]
pub extern "C" fn set_visual_seed(seed: u32) {
    APP.with(|a| a.borrow_mut().world.visual_seed = seed.max(1));
}
#[no_mangle]
pub extern "C" fn populate() -> u32 {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.world.populate();
        a.snapshot();
        a.world.seeds.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn set_quality(low: u32) {
    APP.with(|a| a.borrow_mut().world.low_quality = low != 0);
}

#[no_mangle]
pub extern "C" fn fast_forward(seconds: u32, wind: f32, light: f32, auto_wind: u32, auto_sun: u32) -> u32 {
    APP.with(|cell| {
        let mut a = cell.borrow_mut();
        if a.demo.is_some() { return 0; }
        let steps = seconds.min(320) * 20;
        for _ in 0..steps {
            let t = a.world.time;
            let w = if auto_wind != 0 { 0.48 + (t * 0.3).sin() * 0.4 } else { wind.clamp(0., 1.) };
            let l = if auto_sun != 0 { 0.5 + 0.5 * (t * std::f32::consts::TAU / 40.).cos() } else { light.clamp(0., 1.) };
            a.world.wind = mix(a.world.wind, w, 1. - (-0.05_f32 * 3.).exp());
            a.world.light = mix(a.world.light, l, 1. - (-0.05_f32 * 3.).exp());
            a.world.step(0.05);
        }
        a.snapshot();
        steps
    })
}
#[no_mangle]
pub extern "C" fn set_preview(cycle: u32, stage: i32, day: u32) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.demo_stage = stage;
        a.demo_cycle = cycle;
        a.demo_day = day;
        if stage >= 0 {
            a.pan_x = 0.;
            a.pan_y = 0.;
            a.zoom = 1.;
            a.yaw = -0.15;
            a.pitch = -0.22;
        }
        a.demo = if stage < 0 {
            None
        } else {
            Some(model::preview(cycle, stage as u32, day))
        };
        a.demo_time = 0.;
    });
}
#[no_mangle]
pub extern "C" fn frame(
    dt: f32,
    width: f32,
    height: f32,
    wind: f32,
    light: f32,
    auto_wind: u32,
    auto_sun: u32,
    selected: u32,
    focus: u32,
) {
    APP.with(|cell| {
        let mut app = cell.borrow_mut();
        let a = &mut *app;
        let dt = dt.clamp(0., 0.05);
        if focus != a.last_focus {
            a.pan_x = 0.;
            a.pan_y = 0.;
            a.zoom = 1.;
            a.yaw = -0.15;
            a.pitch = -0.22;
            a.last_focus = focus;
        }
        a.selected = selected;
        if a.demo.is_none() {
            let t = a.world.time;
            let wind = if auto_wind != 0 {
                0.48 + (t * 0.3).sin() * 0.4
            } else {
                wind.clamp(0., 1.)
            };
            let light = if auto_sun != 0 {
                0.5 + 0.5 * (t * std::f32::consts::TAU / 40.).cos()
            } else {
                light.clamp(0., 1.)
            };
            a.world.wind = mix(a.world.wind, wind, 1. - (-dt * 3.).exp());
            a.world.light = mix(a.world.light, light, 1. - (-dt * 3.).exp());
            a.world.step(dt);
        } else {
            a.demo_time += dt;
            a.world.time += dt;
            a.world.fan += dt * 4.;
            let stage = a.demo_stage as u32;
            let phase = (a.demo_time * 0.65).sin() * 0.5 + 0.5;
            let mut s = model::preview(a.demo_cycle, stage, a.demo_day);
            let breath = (a.demo_time * 2.).sin();
            if stage == 1 { s.p.y -= phase * 10.; }
            if stage == 2 { s.hooks[0] = 0.35 + phase * 0.65; }
            if stage == 3 {
                s.p.x += (a.demo_time * 0.55).sin() * 32.;
                s.p.y += (a.demo_time * 0.83).sin() * 12.;
                s.p.z += (a.demo_time * 0.7).cos() * 18.;
            }
            if stage == 4 { s.p = s.p.mix(s.anchor, 0.18 + phase * 0.28); }
            if (5..=7).contains(&stage) {
                s.maturity = (s.maturity + breath * 0.035).clamp(0., 1.);
                s.wings = (s.wings + breath * 0.04).clamp(0., 1.);
                s.hooks[1] = (s.hooks[1] + breath * 0.04).clamp(0., 1.);
            }
            if (8..=11).contains(&stage) {
                s.growth = (s.growth - 0.12 + breath * 0.12).clamp(0., 1.);
                if stage == 11 { s.wilt = (s.wilt + breath * 0.09).clamp(0., 1.); }
            }
            if stage == 13 { s.wings = (s.wings + breath * 0.05).clamp(0., 1.); }
            if stage == 14 { s.p = s.p.mix(s.crack, phase * 0.22); }
            if (5..=13).contains(&stage) { s.p = s.floating_position(0.55, a.demo_time); }
            a.world.light = if stage == 11 || stage >= 13 { 0.16 + phase * 0.12 } else { 0.73 + phase * 0.18 };
            a.world.wind = 0.52 + phase * 0.20;
            a.demo = Some(s);
        }
        let seed = a.demo.as_ref().unwrap_or_else(|| {
            a.world
                .seeds
                .iter()
                .find(|s| s.id == selected)
                .unwrap_or(&a.world.seeds[0])
        });
        let base_target = if focus == 2 {
            V::new(0., -270., -210.)
        } else if focus != 0 {
            V::new(seed.p.x, seed.p.y.min(-5.), seed.p.z)
        } else {
            V::new(-60., -230., -75.)
        };
        let aspect = (width / height.max(1.)).max(0.1);
        let distance = if focus == 2 {
            1500_f32.max(1900. / aspect)
        } else if focus != 0 {
            (57. * seed.body_size()).max(23.) * (1. / aspect).max(1.)
        } else {
            740_f32.max(900. / aspect)
        };
        a.pan_scale = (distance * a.zoom * 0.0012).clamp(0.035, 2.2);
        a.pan_limit = if focus == 1 { 30. } else if focus == 2 { 215. } else { 145. };
        a.pan_x = a.pan_x.clamp(-a.pan_limit, a.pan_limit);
        a.pan_y = a.pan_y.clamp(-a.pan_limit, a.pan_limit);
        let target = base_target.add(V::new(
            a.pan_x * a.yaw.cos(), a.pan_y, -a.pan_x * a.yaw.sin(),
        ));
        a.eye = camera(target, a.yaw, a.pitch, distance * a.zoom);
        let l = a.world.light;
        a.draw.data.clear();
        a.draw.cmd(
            30,
            &[mix(21., 84., l), mix(31., 91., l), mix(29., 77., l)],
        );
        a.draw.cmd(
            31,
            &[
                std::f32::consts::PI / 3.1,
                aspect,
                if focus != 0 { 1. } else { 3. },
                12000.,
            ],
        );
        a.draw.cmd(
            32,
            &[
                a.eye.x, a.eye.y, a.eye.z, target.x, target.y, target.z, 0., 1., 0.,
            ],
        );
        a.draw.cmd(
            33,
            &[mix(64., 123., l), mix(70., 123., l), mix(66., 109., l)],
        );
        a.draw.cmd(
            34,
            &[
                mix(82., 181., l),
                mix(88., 160., l),
                mix(71., 126., l),
                -0.5,
                0.8,
                -0.4,
            ],
        );
        a.draw.scene(&a.world);
        if let Some(s) = &a.demo {
            a.draw.seed(s, 0.5, a.demo_time);
            if s.phase == Phase::Reproduce {
                for i in 0..2 {
                    let mut child = Seed::new(1000 + i, 1, s.size() * 0.78, s.crack);
                    child.phase = Phase::Drifting;
                    child.hooks = [1., 0., 0.];
                    child.p = V::new(
                        s.p.x + 12. + i as f32 * 16. + a.demo_time.sin() * 12.,
                        s.p.y - 12. - i as f32 * 8. + (a.demo_time * 1.3).cos() * 8.,
                        s.p.z + 10. + (a.demo_time * 0.7).sin() * 9.,
                    );
                    a.draw.seed(&child, 0.5, a.demo_time);
                }
            }
        } else {
            for s in &a.world.seeds {
                if a.world.population_mode && (focus != 1 || s.id != selected) {
                    a.draw.seed_colony(s, a.world.wind);
                } else {
                    a.draw.seed(s, a.world.wind, a.world.time);
                }
            }
        }
        a.snapshot();
    });
}
impl App {
    fn snapshot(&mut self) {
        self.json.clear();
        let _=write!(self.json,"{{\"rust\":true,\"preview\":{},\"time\":{},\"wind\":{},\"sunlight\":{},\"eyeY\":{},\"yaw\":{},\"pitch\":{},\"zoom\":{},\"panX\":{},\"panY\":{},\"visualSeed\":{},\"populationMode\":{},\"population\":{},\"births\":{},\"deaths\":{},\"seeds\":[",
            self.demo.is_some(),self.world.time,self.world.wind,self.world.light,self.eye.y,self.yaw,self.pitch,self.zoom,self.pan_x,self.pan_y,self.world.visual_seed,
            self.world.population_mode,self.world.seeds.iter().filter(|s|s.phase!=Phase::Dead).count(),self.world.total_births,self.world.total_deaths);
        for (i, s) in self.world.seeds.iter().enumerate() {
            if i > 0 {
                self.json.push(',');
            }
            seed_json(&mut self.json, s);
        }
        self.json.push_str("],\"observed\":");
        let s = self.demo.as_ref().unwrap_or_else(|| {
            self.world
                .seeds
                .iter()
                .find(|s| s.id == self.selected)
                .unwrap_or(&self.world.seeds[0])
        });
        seed_json(&mut self.json, s);
        self.json.push('}');
    }
}
fn seed_json(json: &mut String, s: &Seed) {
    let habitat = s.habitat.map(|i| i as i32).unwrap_or(-1);
    let _=write!(json,"{{\"id\":{},\"phase\":\"{}\",\"cycle\":{},\"days\":{},\"nights\":{},\"size\":{},\"growth\":{},\"wilt\":{},\"wings\":{},\"generation\":{},\"habitat\":{},\"offspring\":{},\"x\":{},\"y\":{},\"z\":{},\"anchorX\":{},\"anchorY\":{},\"geneSail\":{},\"geneWind\":{},\"genePigment\":{}}}",
        s.id,s.phase.name(),s.cycle,s.days,s.nights,s.size(),s.growth,s.wilt,s.wings,s.generation,habitat,s.offspring,s.p.x,s.p.y,s.p.z,s.anchor.x,s.anchor.y,s.gene_sail,s.gene_wind,s.gene_pigment);
}
#[no_mangle]
pub extern "C" fn draw_ptr() -> *const f32 {
    APP.with(|a| a.borrow().draw.data.as_ptr())
}
#[no_mangle]
pub extern "C" fn draw_len() -> usize {
    APP.with(|a| a.borrow().draw.data.len())
}
#[no_mangle]
pub extern "C" fn state_ptr() -> *const u8 {
    APP.with(|a| a.borrow().json.as_ptr())
}
#[no_mangle]
pub extern "C" fn state_len() -> usize {
    APP.with(|a| a.borrow().json.len())
}
#[no_mangle]
pub extern "C" fn test_step(seconds: f32, light: f32, wind: f32) {
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.world.light = light;
        a.world.wind = wind;
        for _ in 0..(seconds.max(0.).min(1000.) * 20.) as u32 {
            a.world.step(0.05);
        }
        a.snapshot();
    });
}

fn advance(seed: &mut Seed, seconds: f32, light: f32, wind: f32) -> u32 {
    let mut releases = 0;
    for i in 0..(seconds * 20.) as u32 {
        if seed.update(0.05, light, wind, i as f32 * 0.05) {
            releases += 1;
        }
    }
    releases
}
/// Executed against the compiled WASM by tests/check-wasm.cjs.
#[no_mangle]
pub extern "C" fn check_model() -> u32 {
    let mut s = Seed::new(1, 0, 1., CRACKS[0]);
    advance(&mut s, 4., 1., 0.);
    assert_eq!(s.phase, Phase::Emerging);
    advance(&mut s, 6., 1., 0.);
    advance(&mut s, 5., 1., 0.);
    assert_eq!(s.phase, Phase::Hook);
    advance(&mut s, 0.1, 1., 0.8);
    assert_eq!(s.phase, Phase::Drifting);
    let mut total = 0;
    for cycle in 1..=7 {
        s.cycle = cycle;
        s.habitat = Some(0);
        s.anchor = anchor_at(HABITATS[0], 0.6);
        s.phase = Phase::Attaching;
        s.timer = 0.;
        advance(&mut s, 2.1, 1., 0.8);
        assert_eq!(s.phase, Phase::Juvenile);
        for night in 1..=3 {
            advance(&mut s, 8., 0., 0.8);
            assert_eq!(s.nights, night - 1);
            assert_eq!(s.growth, 0.);
            assert_eq!(s.wilt, 0.);
            advance(&mut s, 3.1, 1., 0.8);
        }
        assert_eq!(s.phase, Phase::Adult);
        for day in 1..=7 {
            total += advance(&mut s, 8., 1., 0.8);
            total += advance(&mut s, 8., 0., 0.8);
            assert_eq!(s.days, day - 1);
            assert_eq!(total, (cycle - 1) as u32, "No early reproduction");
            s.update(0.05, 1., 0.8, 0.);
            assert_eq!(s.days, day);
        }
        assert_eq!(s.phase, Phase::Reproduce);
        total += advance(&mut s, 5.2, 1., 0.8);
        assert_eq!(total, cycle as u32);
        advance(&mut s, 5.2, 0., 0.8);
        assert_eq!(s.phase, Phase::Falling);
        advance(&mut s, 4.2, 0., 0.8);
        if cycle < 7 {
            assert_eq!(s.phase, Phase::Soil);
            assert_eq!(s.cycle, cycle + 1);
        } else {
            assert_eq!(s.phase, Phase::Dead);
        }
    }
    // Capacity derives from body clearance, rather than a two-per-outlet limit.
    let mut w = World::default();
    w.seeds.clear();
    for id in 1..=12 {
        let mut seed = Seed::new(id, 1, 0.65, CRACKS[0]);
        seed.p = HABITATS[0].p;
        let (h, a) = w.find_anchor(&seed).expect("available perimeter");
        seed.habitat = Some(h);
        seed.anchor = a;
        seed.phase = Phase::Juvenile;
        w.seeds.push(seed);
    }
    assert!(w.seeds.iter().filter(|s| s.habitat == Some(0)).count() > 2);
    for a in &w.seeds {
        for b in &w.seeds {
            if a.id != b.id && a.habitat == b.habitat {
                assert!(a.anchor.distance(b.anchor) >= 22. * (a.size() + b.size()) + 6.);
            }
        }
    }
    for cycle in 1..=7 {
        for stage in 0..16 {
            let p = model::preview(cycle, stage, 7);
            for yaw in [-3., -1., 0., 1., 3.] {
                for pitch in [-2., 0., 2.] {
                    let eye = camera(p.p, yaw, pitch, 125.);
                    assert!(eye.y <= -18.);
                }
            }
        }
    }
    // A drifting seed uses seek steering instead of teleporting or following
    // a fixed interpolation path: velocity changes gradually toward the anchor.
    let mut steering_seed = Seed::new(700, 1, 0.8, CRACKS[0]);
    steering_seed.phase = Phase::Drifting;
    steering_seed.habitat = Some(0);
    steering_seed.anchor = anchor_at(HABITATS[0], 0.42);
    let target = steering_seed.floating_position(0.7, 0.);
    let before = steering_seed.p.distance(target);
    steering_seed.update(0.05, 1., 0.7, 0.05);
    assert!(steering_seed.velocity.magnitude() > 0.);
    advance(&mut steering_seed, 10., 1., 0.7);
    assert!(steering_seed.p.distance(target) < before || steering_seed.phase == Phase::Attaching);
    7
}

#[no_mangle]
pub extern "C" fn check_population() -> u32 {
    let mut world = World::default();
    world.visual_seed = 247;
    world.populate();
    assert_eq!(world.seeds.len(), 30);
    assert!(world.seeds.iter().any(|s| (s.gene_sail - world.seeds[0].gene_sail).abs() > 0.1));
    let founders = world.seeds.clone();
    for i in 30..100 {
        let mut s = founders[i % founders.len()].clone();
        s.id = i as u32 + 1;
        s.phase = Phase::Drifting;
        s.habitat = None;
        s.p.x += (i as f32 - 65.) * 9.;
        s.p.z += ((i % 10) as f32 - 5.) * 11.;
        world.seeds.push(s);
    }
    assert_eq!(world.seeds.len(), 100);
    for _ in 0..200 {
        world.wind = 0.65;
        world.light = 0.8;
        world.step(0.05);
    }
    assert!(world.seeds.iter().all(|s| s.p.x.is_finite() && s.p.y.is_finite() && s.p.z.is_finite()));
    world.seeds.len() as u32
}
