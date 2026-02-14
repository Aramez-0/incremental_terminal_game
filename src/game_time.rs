use std::time::Duration;
use std::thread::{sleep, spawn};
use std::fs::{read_to_string, write};

pub struct GameTime {
    pub days: i32,
    pub hours: i32,
    pub minutes: i32,
}

impl GameTime {
    fn increment_minutes_by_1(&mut self) {
        if self.minutes < 60 {
            self.minutes += 1;
        } else {
            self.minutes = 0;
            self.increment_hours_by_1();
        }
    }

    fn increment_hours_by_1(&mut self) {
        if self.hours < 24 {
            self.hours += 1;
        } else {
            self.hours = 0;
            self.increment_days_by_1();
        }
    }

    fn increment_days_by_1(&mut self) {
        self.days += 1;
    }
}

// game_time runs the risk of getting muddled when more than one instance of the game is running at a time.

pub fn get_game_time_from_file() -> GameTime {
    let game_time_string = read_to_string("./save_data/game_time.txt").expect("could not read from ./save_data/game_time");
    let game_time_string_lines = game_time_string.lines();
    let mut days = 0;
    let mut hours = 0;
    let mut minutes = 0;
    for unit in game_time_string_lines {
        let split_unit: Vec<&str> = unit.split('=').collect();
        let (key, value) = (split_unit[0], split_unit[1]);
        match key {
            "days" => {days = value.parse::<i32>().unwrap()},
            "hours" => {hours = value.parse::<i32>().unwrap()},
            "minutes" => {minutes = value.parse::<i32>().unwrap()},
            _ => {},
        }
    }
    GameTime { days, hours, minutes }
}

pub fn run_game_time() {
    spawn(|| {
        let mut game_time = get_game_time_from_file();
        loop {
            sleep(Duration::from_mins(1));
            game_time.increment_minutes_by_1();
            save_game_time(&mut game_time);
        }
    });
}

fn save_game_time(game_time: & mut GameTime) {
    let game_time_string = format!("days={}\nhours={}\nminutes={}", game_time.days, game_time.hours, game_time.minutes);
    write("./save_data/game_time.txt", game_time_string).expect("could not write to ./save_data/game_time.txt");
}
