//! Grafik radar sebagai SVG, pusat (200, 160), jari-jari 120.
use std::f64::consts::TAU;

const RADIUS: f64 = 120.0;

pub struct Radar {
    pub rings: Vec<String>,
    pub shape: String,
    pub axes: Vec<Axis>,
}

pub struct Axis {
    pub label: String,
    pub value: f64,
    pub x: String,
    pub y: String,
    pub point_x: String,
    pub point_y: String,
    pub label_x: String,
    pub label_y: String,
    pub anchor: &'static str,
}

pub fn radar(skills: &[(String, f64)]) -> Radar {
    let at = |i: usize, r: f64| {
        let angle = TAU * i as f64 / skills.len() as f64;
        (200.0 + r * angle.sin(), 160.0 - r * angle.cos())
    };
    let polygon = |radius: &dyn Fn(usize) -> f64| {
        (0..skills.len())
            .map(|i| at(i, radius(i)))
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    Radar {
        rings: (1..=5).map(|n| polygon(&|_| RADIUS * n as f64 / 5.0)).collect(),
        shape: polygon(&|i| RADIUS * skills[i].1 / 100.0),
        axes: skills
            .iter()
            .enumerate()
            .map(|(i, (label, value))| {
                let value = *value;
                let (x, y) = at(i, RADIUS);
                let (point_x, point_y) = at(i, RADIUS * value / 100.0);
                let (label_x, label_y) = at(i, RADIUS + 16.0);
                Axis {
                    label: label.clone(),
                    value,
                    x: format!("{x:.1}"),
                    y: format!("{y:.1}"),
                    point_x: format!("{point_x:.1}"),
                    point_y: format!("{point_y:.1}"),
                    label_x: format!("{label_x:.1}"),
                    label_y: format!("{label_y:.1}"),
                    anchor: match label_x - 200.0 {
                        d if d > 1.0 => "start",
                        d if d < -1.0 => "end",
                        _ => "middle",
                    },
                }
            })
            .collect(),
    }
}
