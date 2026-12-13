use crate::model::*;
use std::f32::consts::{PI, TAU};
pub struct Draw {
    pub data: Vec<f32>,
}
impl Draw {
    pub fn new() -> Self {
        Self {
            data: Vec::with_capacity(60000),
        }
    }
    pub fn cmd(&mut self, op: u32, args: &[f32]) {
        self.data.push(op as f32);
        self.data.push(args.len() as f32);
        self.data.extend_from_slice(args);
    }
    fn push(&mut self) {
        self.cmd(0, &[]);
    }
    fn pop(&mut self) {
        self.cmd(1, &[]);
    }
    fn at(&mut self, p: V) {
        self.cmd(2, &[p.x, p.y, p.z]);
    }
    fn rx(&mut self, a: f32) {
        self.cmd(3, &[a]);
    }
    fn rz(&mut self, a: f32) {
        self.cmd(5, &[a]);
    }
    fn scale(&mut self, x: f32, y: f32, z: f32) {
        self.cmd(6, &[x, y, z]);
    }
    fn material(&mut self, c: [f32; 3]) {
        self.cmd(7, &c);
        self.cmd(15, &[]);
    }
    fn emissive(&mut self, c: [f32; 3]) {
        self.cmd(21, &c);
        self.cmd(15, &[]);
    }
    fn line(&mut self, a: V, b: V, color: [f32; 3], weight: f32) {
        self.cmd(12, &[color[0], color[1], color[2], 220.]);
        self.cmd(13, &[weight]);
        self.cmd(14, &[a.x, a.y, a.z, b.x, b.y, b.z]);
    }
    fn box_at(&mut self, p: V, size: V, c: [f32; 3]) {
        self.push();
        self.at(p);
        self.material(c);
        self.cmd(8, &[size.x, size.y, size.z]);
        self.pop();
    }
    fn ball(&mut self, p: V, r: f32, shape: V, c: [f32; 3]) {
        self.push();
        self.at(p);
        self.scale(shape.x, shape.y, shape.z);
        self.material(c);
        self.cmd(9, &[r, 18., 12.]);
        self.pop();
    }
    fn glow_ball(&mut self, p: V, r: f32, shape: V, c: [f32; 3]) {
        self.push();
        self.at(p);
        self.scale(shape.x, shape.y, shape.z);
        self.emissive(c);
        self.cmd(9, &[r, 18., 12.]);
        self.pop();
    }
    fn leaf_at(&mut self, p: V, length: f32, width: f32, tilt: f32, c: [f32; 3]) {
        self.push();
        self.at(p);
        self.rz(tilt);
        self.cmd(16, &[c[0], c[1], c[2], 235.]);
        self.cmd(15, &[]);
        self.cmd(17, &[]);
        for (t, spread) in [(0., 0.), (0.30, 0.75), (0.65, 1.), (1., 0.)] {
            self.cmd(18, &[length * t, -width * spread, (t * PI).sin() * 2.]);
            self.cmd(18, &[length * t, width * spread, (t * PI).sin() * 2.]);
        }
        self.cmd(19, &[]);
        self.line(V::new(0., 0., 2.1), V::new(length, 0., 2.1), [134., 170., 109.], 0.55);
        self.pop();
    }
    fn rod(&mut self, a: V, b: V, r: f32, c: [f32; 3]) {
        let d = V::new(b.x - a.x, b.y - a.y, b.z - a.z);
        let len = a.distance(b);
        if len < 0.001 {
            return;
        }
        self.push();
        self.at(a.mix(b, 0.5));
        let axis = if d.x.abs() + d.z.abs() < 0.001 {
            V::new(1., 0., 0.)
        } else {
            V::new(d.z, 0., -d.x)
        };
        self.cmd(
            20,
            &[(d.y / len).clamp(-1., 1.).acos(), axis.x, axis.y, axis.z],
        );
        self.material(c);
        self.cmd(10, &[r, len, 8., 1.]);
        self.pop();
    }
    fn torus(&mut self, r: f32, t: f32, c: [f32; 3]) {
        self.material(c);
        self.cmd(11, &[r, t, 40., 8.]);
    }
    pub fn scene(&mut self, w: &World) {
        self.atrium_scene(w);
    }
    fn atrium_scene(&mut self, w: &World) {
        let light = w.light;
        let rand = |key| random01(w.visual_seed, key);
        let stone = [mix(55., 106., light), mix(62., 102., light), mix(58., 85., light)];
        let iron = [mix(47., 77., light), mix(68., 91., light), mix(66., 78., light)];
        let leaf = [mix(49., 104., light), mix(89., 175., light), mix(68., 108., light)];

        // A broken vertical airwell opens to the sky. Machine rings float in its void.
        for x in [-565., 565.] {
            // Rear wall and two narrow forward piers carry the floors and crossbeams.
            self.box_at(V::new(x, 45., -490.), V::new(130., 1870., 350.), stone);
            for pier_z in [-200., 90.] {
                self.box_at(V::new(x.signum() * 535., 45., pier_z),
                    V::new(70., 1870., if pier_z < 0. { 210. } else { 250. }), stone);
            }
            for tier in 0..7 {
                let y = -705. + tier as f32 * 250.;
                self.box_at(V::new(x * 0.82, y, -455.), V::new(230., 16., 290.), iron);
                self.box_at(V::new(x * 0.82, y - 11., -302.), V::new(230., 7., 8.), [127., 112., 77.]);
                self.box_at(V::new(x, y + 112., -311.), V::new(42., 160., 8.), [31., 57., 54.]);
                self.box_at(V::new(x.signum() * 535., y, -90.),
                    V::new(70., 14., 600.), iron);
            }
        }
        self.push();
        self.at(V::new(0., -250., -1080.));
        self.torus(440., 9., [73., 105., 91.]);
        self.torus(475., 2., [134., 121., 80.]);
        self.pop();
        for i in 0..48 {
            let a = i as f32 * TAU / 48.;
            let b = (i + 1) as f32 * TAU / 48.;
            let p = V::new(a.cos() * 447., -250. + a.sin() * 447., -1068.);
            let q = V::new(b.cos() * 447., -250. + b.sin() * 447., -1068.);
            self.rod(p, q, 3.8, [50., 90., 62.]);
            if rand(100 + i) > 0.36 {
                self.leaf_at(p, 20. + rand(200 + i) * 25., 7. + rand(300 + i) * 8., a + PI * (0.2 + rand(400 + i) * 0.5),
                    if i % 6 == 0 { [138., 188., 102.] } else { [88., 159., 99.] });
            }
            if i % 8 == 0 {
                self.glow_ball(p.add(V::new(0., 0., 8.)), 5., V::new(1., 1., 1.),
                    [170., 131., 86.]);
            }
        }
        self.glow_ball(V::new(150., -470., -1220.), 138., V::new(1., 1., 0.12),
            [mix(42., 232., light), mix(78., 190., light), mix(73., 113., light)]);
        self.push();
        self.at(V::new(150., -470., -1210.));
        self.emissive([mix(48., 191., light), mix(68., 145., light), mix(64., 92., light)]);
        self.cmd(11, &[157., 1.5, 48., 8.]);
        self.pop();
        // Thin plumbing and cable runs connect the remaining power island.
        for x in [-360., 355.] {
            self.rod(V::new(x, -695., -370.), V::new(x, -5., -370.), 5., [95., 111., 89.]);
            for y in [-540., -265., -25.] {
                self.box_at(V::new(x, y, -347.), V::new(32., 14., 15.), [139., 117., 78.]);
            }
        }
        // The old roof is gone. Four fractured floor ledges remain attached to
        // the building ribs; seeds emerge from their seams above the open shaft.
        let ledges = [
            (V::new(-270., 12., 230.), V::new(245., 24., 216.)),
            (V::new(139., 12., 222.), V::new(356., 24., 230.)),
            (V::new(-69., 12., -43.), V::new(225., 24., 177.)),
            (V::new(277., 12., -43.), V::new(190., 24., 190.)),
        ];
        for (index, (p, size)) in ledges.iter().enumerate() {
            self.box_at(*p, *size, stone);
            self.box_at(V::new(p.x, p.y + 15., p.z),
                V::new(size.x - 17., 5., size.z - 17.), iron);
            let wall_x = if p.x < 0. { -500. } else { 500. };
            self.box_at(V::new((wall_x + p.x) * 0.5, 17., p.z - size.z * 0.28),
                V::new((wall_x - p.x).abs() + 45., 21., 25.), [105., 94., 72.]);
            self.box_at(V::new((wall_x + p.x) * 0.5, 17., p.z + size.z * 0.28),
                V::new((wall_x - p.x).abs() + 45., 21., 25.), [105., 94., 72.]);
            for z_side in [-1., 1.] {
                let outer = V::new(p.x, 22., p.z + z_side * size.z * 0.33);
                self.rod(outer, V::new(wall_x, 140. + index as f32 * 25., outer.z - 90.),
                    5.5, [112., 99., 74.]);
                self.box_at(V::new(p.x, 500., outer.z),
                    V::new(13., 1000., 13.), [91., 86., 68.]);
            }
        }
        for (patch, c) in CRACKS.iter().enumerate() {
            for blade in (0..16).step_by(if w.low_quality { 2 } else { 1 }) {
                let a = blade as f32 * TAU / 16.;
                let r = 8. + rand(500 + patch as u32 * 31 + blade) * 35.;
                let p = V::new(c.x + a.cos() * r, -2., c.z + a.sin() * r * 0.8);
                self.ball(p, 5. + (blade % 3) as f32 * 2., V::new(1.4, 0.08, 0.6),
                    if (blade + patch as u32) % 3 == 0 { [99., 123., 74.] } else { leaf });
            }
        }
        for c in CRACKS {
            for j in -4..4 {
                let x = c.x + j as f32 * 10.;
                let z = c.z + (j as f32 * 0.83).sin() * 6.;
                self.line(V::new(x, -1.4, z), V::new(x + 10., -1.4, z + 2.), [47., 47., 40.], 2.2);
                if j % 2 == 0 {
                    self.ball(V::new(x, -3., z + 6.), 6., V::new(0.6, 0.15, 1.5), leaf);
                }
            }
        }
        // Solar panels sit on the left service galleries, not in mid-air.
        self.panel(-463., -463., -445.);
        self.panel(-463., -213., -445.);
        for h in HABITATS {
            let (beam_y, beam_z) = match h.kind {
                0 => (-690., h.p.z - 18.),
                1 => (-550., h.p.z + 19.),
                _ => (-600., h.p.z + 44.),
            };
            self.box_at(V::new(0., beam_y, beam_z), V::new(1010., 12., 12.), iron);
            self.habitat(h, w.fan);
            for side in [-1., 1.] {
                if w.low_quality && side > 0. { continue; }
                let root = anchor_at(h, if side < 0. { 0.38 } else { 0.12 });
                let tip = V::new(root.x + side * 23., root.y + 75. + rand(2100 + h.kind * 2 + if side > 0. { 1 } else { 0 }) * 55., root.z + 14.);
                self.vine(root, tip, 1.2, leaf, w.time, w.wind);
            }
        }
        // Every hanging plant begins on a real gallery rail.
        for i in (0..18).step_by(if w.low_quality { 3 } else { 1 }) {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let x = side * 463. + (rand(700 + i) - 0.5) * 195.;
            let tier = (i / 6) as f32;
            let y = -705. + tier * 250. - 11.;
            let root = V::new(x, y, -302.);
            let end = V::new(x - side * (18. + rand(900 + i) * 48.), y + 80. + rand(1000 + i) * 140., -286.);
            self.vine(root, end, 1.7, leaf, w.time, w.wind);
        }
        for side in [-1., 1.] {
            let root = V::new(side * 395., -4., -332.);
            let crown = V::new(side * 360., -535., -330.);
            self.rod(V::new(if side < 0. { -360. } else { 355. }, -4., -370.), root, 3.2, [83., 102., 78.]);
            self.rod(V::new(if side < 0. { -360. } else { 355. }, -535., -370.), crown, 2.3, [83., 102., 78.]);
            self.vine(root, crown, 6., leaf, w.time, w.wind);
            for branch in (0..7).step_by(if w.low_quality { 2 } else { 1 }) {
                let t = 0.15 + branch as f32 * 0.107 + rand(1100 + branch as u32 + if side > 0. { 50 } else { 0 }) * 0.035;
                let from = root.mix(crown, t);
                let to = V::new(from.x - side * (85. + branch as f32 * 12.),
                    from.y - 30. - (branch % 3) as f32 * 28., from.z + 45.);
                self.rod(from, to, 2.8 - branch as f32 * 0.17, [53., 79., 55.]);
                for leaf_index in (0..4).step_by(if w.low_quality { 2 } else { 1 }) {
                    let p = from.mix(to, 0.24 + leaf_index as f32 * 0.19 + rand(1200 + branch as u32 * 7 + leaf_index) * 0.09);
                    self.leaf_at(p, (23. + rand(1300 + branch as u32 * 7 + leaf_index) * 16.) * -side, 7. + rand(1400 + leaf_index) * 5., side * 0.45,
                        if leaf_index % 2 == 0 { [105., 169., 93.] } else { [132., 177., 94.] });
                }
            }
        }
        // Flowering stems grow out of the two continuous plumbing rails.
        for i in (0..12).step_by(if w.low_quality { 2 } else { 1 }) {
            let pipe_x = if i < 6 { -360. } else { 355. };
            let x = pipe_x + if i < 6 { 13. } else { -13. };
            let y = -665. + rand(1500 + i) * 630.;
            let p = V::new(x, y, -351.);
            self.rod(V::new(pipe_x, y, -370.), p, 1.9, [71., 124., 76.]);
            self.ball(p, 10., V::new(1., 1., 0.4), [60., 114., 74.]);
            for petal in 0..5 {
                let a = petal as f32 * TAU / 5.;
                self.ball(V::new(x + a.cos() * 8., y + a.sin() * 8., -347.), 4.5,
                    V::new(0.85, 1.4, 0.3),
                    if i % 3 == 0 { [186., 130., 101.] } else { [195., 164., 103.] });
            }
            self.glow_ball(V::new(x, y, -343.), 3., V::new(1., 1., 1.), [233., 186., 111.]);
        }
        // Air and seed motes move through the same space as the organisms.
        for i in (0..28).step_by(if w.low_quality { 2 } else { 1 }) {
            let x = (rand(1600 + i) - 0.5) * 740.;
            let z = (rand(1700 + i) - 0.5) * 610.;
            let y = -32. - (rand(1800 + i) * 460. + w.time * (4. + w.wind * 8.)) % 460.;
            let r = 1.1 + rand(1900 + i) * 1.5;
            self.glow_ball(V::new(x, y, z), r, V::new(1., 1., 1.),
                if i % 3 == 0 { [142., 109., 63.] } else { [68., 116., 83.] });
        }
    }
    fn vine(&mut self, start: V, end: V, radius: f32, leaf: [f32; 3], time: f32, wind: f32) {
        let mut previous = start;
        for step in 1..=12 {
            let t = step as f32 / 12.;
            let p = V::new(mix(start.x, end.x, t) + (t * TAU * 1.35).sin() * 8.,
                mix(start.y, end.y, t), mix(start.z, end.z, t) + (t * TAU).cos() * 5.);
            self.rod(previous, p, radius * (1. - t * 0.55), [54., 91., 62.]);
            if step % 2 == 0 {
                let side = if step % 4 == 0 { 1. } else { -1. };
                let flutter = (time * 1.4 + step as f32).sin() * wind * 3.;
                self.leaf_at(V::new(p.x + side * flutter, p.y - 4., p.z + 2.),
                    side * 25. * (1. - t * 0.25), 8. * (1. - t * 0.25), side * 0.4, leaf);
            }
            previous = p;
        }
    }
    fn panel(&mut self, x: f32, floor_y: f32, z: f32) {
        for sx in [-38., 38.] {
            for sz in [-60., 60.] {
                let height = 53. + 0.32_f32.sin() * sz;
                self.box_at(
                    V::new(x + sx, floor_y - height / 2., z + sz * 0.32_f32.cos()),
                    V::new(4., height, 4.),
                    [151., 177., 175.],
                );
            }
        }
        self.push();
        self.at(V::new(x, floor_y - 53., z));
        self.rx(0.32);
        self.box_at(V::default(), V::new(104., 5., 164.), [151., 177., 175.]);
        self.box_at(V::new(0., -3., 0.), V::new(98., 2., 158.), [48., 83., 111.]);
        for a in (-32..=32).step_by(16) {
            self.line(
                V::new(a as f32, -4., -78.),
                V::new(a as f32, -4., 78.),
                [117., 155., 176.],
                0.7,
            );
        }
        for b in (-60..=60).step_by(20) {
            self.line(
                V::new(-48., -4., b as f32),
                V::new(48., -4., b as f32),
                [117., 155., 176.],
                0.7,
            );
        }
        self.pop();
    }
    fn habitat(&mut self, h: Habitat, angle: f32) {
        let x = h.p.x;
        let z = h.p.z;
        let metal = [84., 105., 90.];
        let steel = [151., 139., 100.];
        let dark = [27., 46., 42.];
        if h.kind == 0 {
            // Suspended turbine. The exact front rim remains the hook anchor.
            for side in [-1., 1.] {
                self.rod(V::new(x + side * 60., -675., z - 18.),
                    V::new(x + side * 60., h.p.y - 47., z - 18.), 2.2, steel);
                self.rod(V::new(x + side * 60., h.p.y - 47., z - 18.),
                    V::new(x + side * 70., h.p.y + 20., z + 8.), 2.4, steel);
            }
            self.push();
            self.at(V::new(x, h.p.y, z + 14.));
            self.torus(76., 4.5, steel);
            self.torus(83., 1.2, [96., 156., 118.]);
            self.push();
            self.rz(angle);
            for i in 0..7 {
                self.push();
                self.rz(i as f32 * TAU / 7.);
                self.at(V::new(34., 0., -8.));
                self.rz(-0.4);
                self.box_at(V::default(), V::new(57., 13., 2.), metal);
                self.pop();
            }
            self.ball(V::new(0., 0., -8.), 9., V::new(1., 1., 1.), steel);
            self.pop();
            for r in [31., 55.] {
                self.torus(r, 0.45, [102., 145., 109.]);
            }
            self.emissive([45., 115., 91.]);
            self.cmd(11, &[74., 0.55, 40., 8.]);
            self.pop();
            for i in 0..12 {
                let a = i as f32 * TAU / 12.;
                let p = V::new(x + a.cos() * 78., h.p.y + a.sin() * 78., z + 17.);
                if i % 3 == 0 {
                    self.ball(p, 5., V::new(1.3, 0.5, 0.45), [145., 166., 101.]);
                }
            }
        } else if h.kind == 1 {
            self.box_at(V::new(x, -72., z + 23.), V::new(153., 108., 5.), steel);
            self.box_at(V::new(x, -72., z + 27.), V::new(138., 94., 3.), dark);
            for row in 0..6 {
                self.push();
                self.at(V::new(x, -116. + row as f32 * 18., z + 27.));
                self.rx(-0.3);
                self.box_at(V::default(), V::new(140., 4., 13.), metal);
                self.pop();
            }
            for side in [-1., 1.] {
                self.rod(V::new(x + side * 65., -22., z + 19.),
                    V::new(x + side * 65., -550., z + 19.), 3., steel);
            }
        } else {
            self.box_at(V::new(x, -117., z + 61.), V::new(118., 49., 5.), steel);
            self.box_at(V::new(x, -117., z + 64.), V::new(103., 37., 3.), dark);
            for col in (-40..=40).step_by(16) {
                self.box_at(
                    V::new(x + col as f32, -117., z + 66.),
                    V::new(2., 37., 2.), metal,
                );
            }
            self.rod(V::new(x, -140., z + 44.), V::new(x, -600., z + 44.), 4., steel);
        }
    }
    pub fn seed(&mut self, s: &Seed, wind: f32, time: f32) {
        if s.phase == Phase::Dead {
            return;
        }
        let size = s.body_size();
        let attached = matches!(
            s.phase,
            Phase::Attaching | Phase::Juvenile | Phase::Adult | Phase::Reproduce | Phase::Withering
        );
        for i in 0..3 {
            let length = s.hooks[i];
            if length < 0.01 {
                continue;
            }
            let a = V::new(s.p.x + (i as f32 - 1.) * 1.2 * size, s.p.y + size, s.p.z);
            let dest = if attached {
                V::new(s.anchor.x + (i as f32 - 1.) * 2., s.anchor.y, s.anchor.z)
            } else {
                V::new(a.x + 6. * size, a.y - 10. * size, a.z + 2. * size)
            };
            let end = a.mix(dest, length);
            let mut prev = a;
            for k in 1..=14 {
                let t = k as f32 / 14.;
                let mut p = a.mix(end, t);
                p.y += (t * PI).sin() * if attached { 8. } else { -3. * size };
                self.line(prev, p, [86., 123., 101.], 0.6);
                prev = p;
            }
            self.line(
                end,
                V::new(end.x + 1.5 * size, end.y - 1.5 * size, end.z),
                [86., 123., 101.],
                0.6,
            );
        }
        self.push();
        self.at(s.p);
        let burial = if s.phase == Phase::Soil { 0.35 } else { 1. };
        self.rz(
            if matches!(s.phase, Phase::Soil | Phase::Emerging | Phase::Hook) {
                -0.15
            } else {
                s.spin
            },
        );
        self.scale(8.5 * size * burial, 8.5 * size * burial, 8.5 * size * burial);
        let body = [
            mix(81., 120., s.wilt) + s.gene_pigment * 27.,
            mix(186., 93., s.wilt) - s.gene_pigment * 20.,
            mix(143., 75., s.wilt) + s.gene_pigment * 16.,
        ];
        self.ball(V::default(), 1., V::new(1., 0.52, 0.72), body);
        if s.phase == Phase::Drifting {
            for i in 0..9 {
                let a = i as f32 * TAU / 9.;
                self.line(
                    V::new(0., -0.4, 0.),
                    V::new(a.cos() * 1.4, -1.1 + a.sin() * 0.45, -0.2),
                    [209., 224., 198.],
                    0.45,
                );
            }
        }
        // Model-space radii keep stem, leaves and hooks proportional at any zoom.
        for ridge in -2..=2 {
            let z = ridge as f32 * 0.18;
            let mut previous = V::new(-0.88, 0., z);
            for j in 1..=12 {
                let t = j as f32 / 12.;
                let p = V::new(mix(-0.88, 0.88, t), -0.46 * (t * PI).sin(), z);
                self.line(previous, p, [168., 197., 145.], 0.45);
                previous = p;
            }
        }
        if s.wings > 0.01 {
            for i in 0..3 {
                self.push();
                self.rz(i as f32 * TAU / 3.);
                self.at(V::new(0., 0., (i as f32 - 1.) * 0.25));
                let open = smooth(wind);
                self.rx(mix(1.0, 0.10, open));
                self.scale(s.wings * s.gene_sail, s.wings * s.gene_sail, s.wings);
                self.cmd(15, &[]);
                self.cmd(16, &[129., 220., 184., 185.]);
                self.cmd(17, &[]);
                for j in 0..=14 {
                    let u = j as f32 / 14.;
                    let reach = mix(1.2, 2.8, open);
                    let x = mix(0.65, reach, u);
                    let breadth = (u * PI).sin() * mix(0.10, 0.65, open);
                    let z =
                        (u * PI).sin() * 0.18 + (time * 2. + u * 3. + i as f32).sin() * wind * 0.02;
                    self.cmd(18, &[x, -breadth, z]);
                    self.cmd(18, &[x, breadth, z]);
                }
                self.cmd(19, &[]);
                self.line(
                    V::new(0.65, 0., 0.),
                    V::new(mix(1.2, 2.8, open), 0., 0.),
                    [192., 225., 197.],
                    0.55,
                );
                self.pop();
            }
        }
        if s.growth > 0.02 {
            self.push();
            self.at(V::new(0., -0.43, 0.32));
            self.rz(s.wilt * 0.75);
            let stem = 1.3 * smooth(s.growth / 0.3);
            self.rod(
                V::default(),
                V::new(0.06, -stem, 0.),
                0.022,
                [86., 123., 72.],
            );
            let leaves = smooth((s.growth - 0.12) / 0.25);
            if leaves > 0.01 {
                for side in [-1., 1.] {
                    self.push();
                    self.at(V::new(side * 0.18 * leaves, -stem * 0.6, 0.));
                    self.rz(side * 0.6);
                    self.ball(
                        V::default(),
                        0.25 * leaves,
                        V::new(1., 0.42, 0.14),
                        [103., 156., 96.],
                    );
                    self.pop();
                }
            }
            let bud = smooth((s.growth - 0.35) / 0.25);
            if bud > 0.01 {
                self.ball(
                    V::new(0.06, -stem, 0.),
                    0.13 * bud,
                    V::new(1., 1.3, 0.8),
                    [191., 131., 123.],
                );
                let flower = smooth((s.growth - 0.62) / 0.38);
                for i in 0..7 {
                    if flower < 0.01 {
                        break;
                    }
                    self.push();
                    self.at(V::new(0.06, -stem, 0.));
                    self.rz(i as f32 * TAU / 7. + 0.12);
                    self.ball(
                        V::new(0., -0.25 * flower, 0.),
                        0.20 * flower,
                        V::new(0.64, 1.12, 0.25),
                        [
                            mix(235., 111., s.wilt),
                            mix(135., 88., s.wilt),
                            mix(113., 75., s.wilt),
                        ],
                    );
                    self.pop();
                }
                self.glow_ball(
                    V::new(0.06, -stem, 0.035),
                    0.07,
                    V::new(1., 1., 0.7),
                    [235., 181., 91.],
                );
            }
            self.pop();
        }
        self.pop();
    }

    pub fn seed_colony(&mut self, s: &Seed, wind: f32) {
        if s.phase == Phase::Dead { return; }
        let size = s.body_size();
        if s.habitat.is_some() && !matches!(s.phase, Phase::Falling | Phase::Soil) {
            self.line(s.p, s.anchor, [94., 142., 111.], 0.55);
        }
        self.push();
        self.at(s.p);
        self.rz(s.spin);
        self.scale(8.5 * size, 8.5 * size, 8.5 * size);
        let body = [
            mix(81., 120., s.wilt) + s.gene_pigment * 27.,
            mix(186., 93., s.wilt) - s.gene_pigment * 20.,
            mix(143., 75., s.wilt) + s.gene_pigment * 16.,
        ];
        self.ball(V::default(), 1., V::new(1., 0.52, 0.72), body);
        if s.wings > 0.05 {
            for i in 0..3 {
                self.push();
                self.rz(i as f32 * TAU / 3.);
                self.ball(V::new(1.5, 0., 0.), 0.8 * s.wings * s.gene_sail,
                    V::new(1.6 + wind, 0.23, 0.09), [135., 205., 174.]);
                self.pop();
            }
        }
        if s.growth > 0.2 {
            self.rod(V::new(0., -0.4, 0.), V::new(0., -1.35, 0.), 0.03, [93., 152., 83.]);
            if s.growth > 0.6 {
                self.ball(V::new(0., -1.45, 0.), 0.42 * s.growth,
                    V::new(1., 0.8, 0.3), [mix(220., 119., s.wilt), 143., 109.]);
            }
        }
        self.pop();
    }
}

pub fn camera(target: V, yaw: f32, pitch: f32, distance: f32) -> V {
    let pitch = pitch.clamp(-1.15, -0.10);
    let mut eye = V::new(
        target.x + yaw.sin() * pitch.cos() * distance,
        (target.y + pitch.sin() * distance).min(-18.),
        target.z + yaw.cos() * pitch.cos() * distance,
    );
    // Camera stays above the roof and outside equipment solids, including close-ups.
    for _ in 0..6 {
        let mut changed = false;
        for h in HABITATS {
            let top = if h.kind == 0 {
                h.p.y - 85.
            } else if h.kind == 1 {
                -135.
            } else {
                -150.
            };
            if (eye.x - h.p.x).abs() < 102.
                && eye.z > h.p.z - 88.
                && eye.z < h.p.z + 82.
                && eye.y > top - 14.
            {
                eye.y = top - 14.;
                changed = true;
            }
        }
        if eye.x.abs() > 377. && eye.x.abs() < 420. && eye.z.abs() < 340. && eye.y > -70. {
            eye.y = -70.;
            changed = true;
        }
        if eye.z < -298. && eye.z > -340. && eye.x.abs() < 420. && eye.y > -70. {
            eye.y = -70.;
            changed = true;
        }
        if !changed {
            break;
        }
    }
    eye
}
