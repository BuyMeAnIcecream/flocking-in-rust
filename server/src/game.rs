use crate::arrow::{Arrow, NeighborData, Obstacle};
use flocking_shared::messages::{Vec2, Color, ArrowState, ObstacleState, FlockingParameters};

/// How many arrows the flock starts with.
const ARROW_COUNT: usize = 60;

/// Fully saturated color for a hue in 0..1.
fn hue_to_color(hue: f32) -> Color {
    let h = hue * 6.0;
    let x = 1.0 - ((h % 2.0) - 1.0).abs();
    let (r, g, b) = match h as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    Color::new(r, g, b, 1.0)
}

pub struct Game {
    pub arrows: Vec<Arrow>,
    pub obstacles: Vec<Obstacle>,
    pub screen_width: f32,
    pub screen_height: f32,
    pub parameters: FlockingParameters,
}

impl Game {
    pub fn new(screen_width: f32, screen_height: f32) -> Self {
        // Spread a flock across the screen with varied headings and a rainbow of colors.
        // A small deterministic generator keeps the start reproducible without extra crates.
        let mut seed: u32 = 0x9E37_79B9;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32) / (u32::MAX as f32)
        };

        let mut arrows = Vec::with_capacity(ARROW_COUNT);
        for i in 0..ARROW_COUNT {
            let position = Vec2::new(next() * screen_width, next() * screen_height);
            let heading = next() * std::f32::consts::TAU;
            let speed = 2.0 + next() * 2.0;
            let velocity = Vec2::new(heading.cos() * speed, heading.sin() * speed);
            let hue = i as f32 / ARROW_COUNT as f32;
            arrows.push(Arrow::new(
                position,
                velocity,
                Vec2::new(0.0, 0.0),
                14.0 + next() * 6.0,
                hue_to_color(hue),
            ));
        }

        Game {
            arrows,
            obstacles: Vec::new(),
            screen_width,
            screen_height,
            parameters: FlockingParameters::default(),
        }
    }

    pub fn add_obstacle(&mut self, x: f32, y: f32) {
        self.obstacles.push(Obstacle {
            position: Vec2::new(x, y),
            radius: 40.0,
        });
    }

    pub fn clear_obstacles(&mut self) {
        self.obstacles.clear();
    }

    pub fn update_parameters(&mut self, parameters: FlockingParameters) {
        self.parameters = parameters;
    }

    pub fn update(&mut self) {
        // Collect neighbor data
        let neighbor_data: Vec<NeighborData> = self.arrows.iter().map(|a| NeighborData {
            position: a.position(),
            velocity: a.velocity(),
            size: a.size(),
        }).collect();
        
        // Update all arrows
        for arrow in &mut self.arrows {
            arrow.update(
                self.screen_width,
                self.screen_height,
                &self.obstacles,
                &neighbor_data,
                &self.parameters,
            );
        }
    }

    pub fn get_state(&self) -> (Vec<ArrowState>, Vec<ObstacleState>, FlockingParameters) {
        let arrows: Vec<ArrowState> = self.arrows.iter().map(|a| ArrowState {
            position: a.position(),
            angle: a.angle(),
            size: a.size(),
            color: a.color(),
        }).collect();
        
        let obstacles: Vec<ObstacleState> = self.obstacles.iter().map(|o| ObstacleState {
            position: Vec2::new(o.position.x, o.position.y),
            radius: o.radius,
        }).collect();
        
        (arrows, obstacles, self.parameters.clone())
    }
}

