#![windows_subsystem = "windows"]

use fltk::{
    app, draw,
    enums::{Color, Event, Font, FrameType, Key},
    frame::Frame,
    prelude::*,
    window::Window,
};
use rs_snake::{Direction, Point, SnakeGame};
use std::{cell::RefCell, rc::Rc};

const CELL_SIZE: i32 = 24;
const PADDING: i32 = 12;
const HEADER_HEIGHT: i32 = 42;
const TICK_SECONDS: f64 = 0.16;
const BOARD_BORDER: i32 = 4;

#[derive(Clone, Copy)]
enum Message {
    Tick,
    Turn(Direction),
    Restart,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app::App::default();
    let game = Rc::new(RefCell::new(SnakeGame::default()));
    let board_width = game.borrow().width() * CELL_SIZE;
    let board_height = game.borrow().height() * CELL_SIZE;

    let mut wind = Window::new(
        100,
        100,
        board_width + PADDING * 2 + BOARD_BORDER * 2,
        board_height + HEADER_HEIGHT + PADDING * 2 + BOARD_BORDER * 2,
        "Snake",
    );
    wind.set_color(Color::from_rgb(244, 238, 224));

    let mut score_frame = Frame::new(PADDING, 8, wind.width() - PADDING * 2, 28, "");
    score_frame.set_label_size(20);
    score_frame.set_label_color(Color::from_rgb(70, 58, 46));
    score_frame.set_frame(FrameType::NoBox);

    let game_for_draw = Rc::clone(&game);
    let mut board = Frame::new(
        PADDING,
        HEADER_HEIGHT,
        board_width + BOARD_BORDER * 2,
        board_height + BOARD_BORDER * 2,
        "",
    );
    board.draw(move |frame| {
        draw_board(frame, &game_for_draw.borrow());
    });

    wind.end();
    wind.show();

    update_score(&mut score_frame, &game.borrow());

    let (sender, receiver) = app::channel::<Message>();
    let tick_sender = sender;
    app::add_timeout3(TICK_SECONDS, move |handle| {
        tick_sender.send(Message::Tick);
        app::repeat_timeout3(TICK_SECONDS, handle);
    });

    wind.handle(move |_, event| {
        if event != Event::KeyDown {
            return false;
        }

        match app::event_key() {
            Key::Up => sender.send(Message::Turn(Direction::Up)),
            Key::Down => sender.send(Message::Turn(Direction::Down)),
            Key::Left => sender.send(Message::Turn(Direction::Left)),
            Key::Right => sender.send(Message::Turn(Direction::Right)),
            key if key == Key::from_char('r') || key == Key::from_char('R') => {
                sender.send(Message::Restart)
            }
            _ => return false,
        };
        true
    });

    while app.wait() {
        if let Some(message) = receiver.recv() {
            let mut game = game.borrow_mut();
            match message {
                Message::Tick => {
                    if !game.is_game_over() {
                        let _ = game.step();
                    }
                }
                Message::Turn(direction) => game.set_direction(direction),
                Message::Restart => game.restart(),
            }

            update_score(&mut score_frame, &game);
            board.redraw();
        }
    }

    Ok(())
}

fn update_score(frame: &mut Frame, game: &SnakeGame) {
    let label = if game.is_game_over() {
        format!("Game Over | Score: {} | Press R to restart", game.score())
    } else {
        format!(
            "Score: {} | Arrow keys to move | R to restart",
            game.score()
        )
    };
    frame.set_label(&label);
}

fn draw_board(frame: &Frame, game: &SnakeGame) {
    draw::set_draw_color(Color::from_rgb(136, 110, 78));
    draw::draw_rectf(frame.x(), frame.y(), frame.w(), frame.h());

    let inner_x = frame.x() + BOARD_BORDER;
    let inner_y = frame.y() + BOARD_BORDER;
    let inner_w = frame.w() - BOARD_BORDER * 2;
    let inner_h = frame.h() - BOARD_BORDER * 2;

    draw::set_draw_color(Color::from_rgb(222, 209, 182));
    draw::draw_rectf(inner_x, inner_y, inner_w, inner_h);

    draw::set_draw_color(Color::from_rgb(188, 170, 141));
    draw::draw_rect(inner_x, inner_y, inner_w, inner_h);

    for y in 0..game.height() {
        for x in 0..game.width() {
            let point = Point { x, y };
            let color = if point == game.food() {
                Color::from_rgb(201, 64, 72)
            } else if point == game.head() {
                Color::from_rgb(55, 122, 72)
            } else if game.occupies(point) {
                Color::from_rgb(94, 166, 84)
            } else {
                Color::from_rgb(241, 232, 214)
            };

            let px = inner_x + x * CELL_SIZE;
            let py = inner_y + y * CELL_SIZE;
            draw::set_draw_color(color);
            draw::draw_rectf(px + 1, py + 1, CELL_SIZE - 2, CELL_SIZE - 2);
        }
    }

    draw::set_draw_color(Color::from_rgb(204, 188, 160));
    for y in 1..game.height() {
        let py = inner_y + y * CELL_SIZE;
        draw::draw_line(inner_x, py, inner_x + inner_w, py);
    }

    for x in 1..game.width() {
        let px = inner_x + x * CELL_SIZE;
        draw::draw_line(px, inner_y, px, inner_y + inner_h);
    }

    if game.is_game_over() {
        draw::set_draw_color(Color::from_rgba_tuple((70, 38, 32, 110)));
        draw::draw_rectf(inner_x, inner_y, inner_w, inner_h);
        draw::set_draw_color(Color::White);
        draw::set_font(Font::HelveticaBold, 28);
        draw::draw_text2(
            "GAME OVER",
            inner_x,
            inner_y + inner_h / 2 - 20,
            inner_w,
            32,
            fltk::enums::Align::Center,
        );
        draw::set_font(Font::Helvetica, 16);
        draw::draw_text2(
            "Press R to restart",
            inner_x,
            inner_y + inner_h / 2 + 8,
            inner_w,
            24,
            fltk::enums::Align::Center,
        );
    } else {
        let head = game.head();
        let px = inner_x + head.x * CELL_SIZE;
        let py = inner_y + head.y * CELL_SIZE;
        draw::set_draw_color(Color::from_rgb(224, 245, 180));
        draw::draw_rect(px + 3, py + 3, CELL_SIZE - 7, CELL_SIZE - 7);
    }
}
