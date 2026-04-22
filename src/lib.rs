use std::collections::VecDeque;

pub const WIDTH: i32 = 20;
pub const HEIGHT: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    fn offset(self, direction: Direction) -> Self {
        let (dx, dy) = direction.delta();
        Self {
            x: self.x + dx,
            y: self.y + dy,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn delta(self) -> (i32, i32) {
        match self {
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }

    fn is_opposite(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Up, Self::Down)
                | (Self::Down, Self::Up)
                | (Self::Left, Self::Right)
                | (Self::Right, Self::Left)
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    Moved,
    AteFood,
    GameOver,
}

pub struct SnakeGame {
    width: i32,
    height: i32,
    snake: VecDeque<Point>,
    direction: Direction,
    next_direction: Direction,
    food: Point,
    score: usize,
    game_over: bool,
}

impl Default for SnakeGame {
    fn default() -> Self {
        Self::new(WIDTH, HEIGHT)
    }
}

impl SnakeGame {
    pub fn new(width: i32, height: i32) -> Self {
        assert!(width >= 4 && height >= 4);
        let center_x = width / 2;
        let center_y = height / 2;
        let snake = VecDeque::from([
            Point {
                x: center_x,
                y: center_y,
            },
            Point {
                x: center_x - 1,
                y: center_y,
            },
            Point {
                x: center_x - 2,
                y: center_y,
            },
        ]);

        let mut game = Self {
            width,
            height,
            snake,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Point { x: 0, y: 0 },
            score: 0,
            game_over: false,
        };
        game.food = game.random_empty_cell().unwrap_or(Point { x: 0, y: 0 });
        game
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn score(&self) -> usize {
        self.score
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn snake(&self) -> &VecDeque<Point> {
        &self.snake
    }

    pub fn head(&self) -> Point {
        *self.snake.front().expect("snake always has a head")
    }

    pub fn food(&self) -> Point {
        self.food
    }

    pub fn is_game_over(&self) -> bool {
        self.game_over
    }

    pub fn occupies(&self, point: Point) -> bool {
        self.snake.iter().any(|segment| *segment == point)
    }

    pub fn set_direction(&mut self, direction: Direction) {
        if !direction.is_opposite(self.direction) {
            self.next_direction = direction;
        }
    }

    pub fn restart(&mut self) {
        *self = Self::new(self.width, self.height);
    }

    pub fn step(&mut self) -> StepOutcome {
        if self.game_over {
            return StepOutcome::GameOver;
        }

        self.direction = self.next_direction;
        let next_head = self.head().offset(self.direction);
        let ate_food = next_head == self.food;
        let tail = *self.snake.back().expect("snake always has a tail");

        if !self.in_bounds(next_head) {
            self.game_over = true;
            return StepOutcome::GameOver;
        }

        let hits_body = self
            .snake
            .iter()
            .any(|segment| *segment == next_head && (ate_food || *segment != tail));
        if hits_body {
            self.game_over = true;
            return StepOutcome::GameOver;
        }

        self.snake.push_front(next_head);

        if ate_food {
            self.score += 1;
            if let Some(food) = self.random_empty_cell() {
                self.food = food;
                StepOutcome::AteFood
            } else {
                self.game_over = true;
                StepOutcome::GameOver
            }
        } else {
            let _ = self.snake.pop_back();
            StepOutcome::Moved
        }
    }

    fn in_bounds(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width && point.y >= 0 && point.y < self.height
    }

    fn random_empty_cell(&self) -> Option<Point> {
        let mut candidates = Vec::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point { x, y };
                if !self.occupies(point) {
                    candidates.push(point);
                }
            }
        }

        if candidates.is_empty() {
            None
        } else {
            Some(candidates[fastrand::usize(0..candidates.len())])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Direction, Point, SnakeGame, StepOutcome};
    use std::collections::VecDeque;

    #[test]
    fn moves_forward() {
        let mut game = SnakeGame::new(10, 10);
        let head = game.head();

        assert_eq!(game.step(), StepOutcome::Moved);
        assert_eq!(
            game.head(),
            Point {
                x: head.x + 1,
                y: head.y,
            }
        );
    }

    #[test]
    fn ignores_reverse_direction() {
        let mut game = SnakeGame::new(10, 10);
        game.set_direction(Direction::Left);

        assert_eq!(game.step(), StepOutcome::Moved);
        assert_eq!(game.direction(), Direction::Right);
    }

    #[test]
    fn eats_food_and_grows() {
        let mut game = SnakeGame::new(8, 8);
        let next_food = Point {
            x: game.head().x + 1,
            y: game.head().y,
        };
        game.food = next_food;
        let original_len = game.snake().len();

        assert_eq!(game.step(), StepOutcome::AteFood);
        assert_eq!(game.score(), 1);
        assert_eq!(game.snake().len(), original_len + 1);
        assert_ne!(game.food(), next_food);
    }

    #[test]
    fn wall_collision_ends_game() {
        let mut game = SnakeGame::new(4, 4);

        assert_eq!(game.step(), StepOutcome::Moved);
        assert_eq!(game.step(), StepOutcome::GameOver);
        assert!(game.is_game_over());
    }

    #[test]
    fn self_collision_ends_game() {
        let mut game = SnakeGame {
            width: 6,
            height: 6,
            snake: VecDeque::from([
                Point { x: 2, y: 2 },
                Point { x: 2, y: 1 },
                Point { x: 1, y: 1 },
                Point { x: 1, y: 2 },
                Point { x: 1, y: 3 },
                Point { x: 2, y: 3 },
            ]),
            direction: Direction::Up,
            next_direction: Direction::Up,
            food: Point { x: 5, y: 5 },
            score: 0,
            game_over: false,
        };

        game.set_direction(Direction::Left);
        assert_eq!(game.step(), StepOutcome::GameOver);
        assert!(game.is_game_over());
    }
}
