mod ball;
mod system;
mod nannou;
mod collision;
mod vec;

fn main() {
    // debug();
    // nannou::run();
    collect();
}

use std::{f32::consts::PI, time::SystemTime};

use ball::Ball;
use system::System;

#[allow(dead_code)]
fn collect() {
    let initial_balls = || {
        let mut balls = Vec::new();
        for i in 1..=15 {
            let ball = Ball::new(
                ((i % 5) as f32 * 25.0 - 200.0, (i / 5) as f32 * 25.0 - 200.0, 10.0),
                (i as f32 * 10.0, rand::random_range(0.0..10.0), i as f32 * 5.0),
                20.0,
                10.0,
            );
            balls.push(ball);
        }
        balls
    };

    let now = SystemTime::now();

    let record = System::record(
        30.0,
        100000,
        30.0,
        initial_balls,
        (500.0, 500.0, 500.0),
    );

    println!("{}", now.elapsed().unwrap().as_millis());

    record.save_to_file("./data.csv");
}

#[allow(dead_code)]
fn debug() {
    let mut balls = Vec::new();
    for i in 1..=2 {
        let ball = Ball::new((i as f32 * 10.0, 10.0, 10.0), (i as f32 * 10.0, 0.0, 0.0), 8.0, 1.0);
        balls.push(ball);
    }

    let mut system = System::new((400.1, 400.0 - PI, 400.0), balls);

    system.advance(0.0);

    for i in 0..1000000 {
        system.advance(1.0);

        dbg!(&system, i);
    }
}
