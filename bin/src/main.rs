use macroquad::prelude::*;

#[macroquad::main("chaikin")]
async fn main() {
    let mut lines: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut circles: Vec<Circle> = Vec::new();
    let mut og_circles: Vec<Circle> = Vec::new();
    let mut original_circles: Vec<Circle> = Vec::new();

    let mut step_mode = false;
    let mut started = false;
    let mut current_step = 0;
    let max_steps = 7;

    let mut last_step_time = 0.0;

    request_new_screen_size(500.0, 500.0);

    loop {
        clear_background(BLACK);
        og_circles.iter().for_each(|c| {
            draw_circle(c.x, c.y, 4.0, WHITE);
        });
        og_circles.iter().for_each(|c| {
            draw_circle(c.x, c.y, 3.0, BLACK);
        });
        circles.iter().for_each(|c| {
            draw_circle(c.x, c.y, c.r, WHITE);
        });

        lines.iter().for_each(|t| {
            draw_line(t.0, t.1, t.2, t.3, 1.0, WHITE);
        });

        if is_mouse_button_pressed(MouseButton::Left) && !started {
            let (x, y) = mouse_position();
            circles.push(Circle::new(x, y, 4.0));
        }
        if is_mouse_button_pressed(MouseButton::Right) && started {
             lines= Vec::new();
             circles= Vec::new();
             og_circles= Vec::new();
             original_circles = Vec::new();
             step_mode = false;
             started = false;
             current_step = 0;
             last_step_time = 0.0;
        }
        if !started && is_key_pressed(KeyCode::Enter) && circles.len() > 2 {
            og_circles = circles.clone();
            original_circles = circles.clone();
            build_lines(&circles, &mut lines);
            step_mode = true;
            started = true;
            current_step = 0;
            last_step_time = get_time();
        } else if !started && is_key_pressed(KeyCode::Enter) && circles.len() == 2 {
            build_lines(&circles, &mut lines);
        }

        if step_mode {
            let now = get_time();

            if now - last_step_time >= 0.6 {
                if current_step == 0 {
                    circles = original_circles.clone();
                    build_lines(&circles, &mut lines);
                } else {
                    circles = chaikin_step(&circles);
                    build_lines(&circles, &mut lines);
                }

                current_step += 1;
                if current_step > max_steps {
                    current_step = 0;
                }

                last_step_time = now;
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}

fn build_lines(circles: &Vec<Circle>, lines: &mut Vec<(f32, f32, f32, f32)>) {
    lines.clear();
    for i in 0..circles.len() - 1 {
        lines.push((circles[i].x, circles[i].y, circles[i + 1].x, circles[i + 1].y));
    }
}

pub fn chaikin_step(circles: &Vec<Circle>) -> Vec<Circle> {
    let mut new_circles = Vec::new();

    for (i, c) in circles.iter().enumerate() {
        if i == circles.len() - 1 {
            new_circles.push(*c);
            break;
        }

        let q = interpolate(c, &circles[i + 1], 0.25);
        let r = interpolate(c, &circles[i + 1], 0.75);

        if i == 0 {
            new_circles.push(*c);
        }

        new_circles.push(q);
        new_circles.push(r);
    }

    new_circles
}

pub fn interpolate(a: &Circle, b: &Circle, t: f32) -> Circle {
    let x = a.x * (1.0 - t) + b.x * t;
    let y = a.y * (1.0 - t) + b.y * t;
    Circle::new(x, y, 1.0)
}
