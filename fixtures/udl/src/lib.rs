//! UDL-defined fixture: exercises `.udl` metadata loading, UDL defaults and
//! docstring-less UDL records/enums/errors.

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug, thiserror::Error)]
pub enum UdlError {
    #[error("divide by zero")]
    DivideByZero,
}

pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

pub fn shift(point: Point, dx: i32, dy: i32) -> Point {
    Point {
        x: point.x + dx,
        y: point.y + dy,
    }
}

pub fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::East => Direction::West,
        Direction::West => Direction::East,
    }
}

pub fn divide(dividend: u32, divisor: u32) -> Result<u32, UdlError> {
    if divisor == 0 {
        Err(UdlError::DivideByZero)
    } else {
        Ok(dividend / divisor)
    }
}

pub struct Defaults {
    pub label: String,
    pub count: u32,
}

pub fn make_defaults(count: u32) -> Defaults {
    Defaults {
        label: "default".to_string(),
        count,
    }
}

pub fn with_defaults(prefix: String, count: u32, suffix: String) -> String {
    format!("{prefix}{}{suffix}", "x".repeat(count as usize))
}

uniffi::include_scaffolding!("udl_fixture");
