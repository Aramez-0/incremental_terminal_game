use std::time::Duration;
use std::thread::{sleep, spawn};
use rand::Rng;
use crate::get_set_vars;

pub struct GameTime {
    pub days: u32,
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
    pub instance: u32,
}

impl GameTime {
    fn increment_seconds_by_1(&mut self) {
        if self.seconds < 59 {
            self.seconds += 1;
        } else {
            self.seconds = 0;
            self.increment_minutes_by_1();
        }
    }

    fn increment_minutes_by_1(&mut self) {
        if self.minutes < 59 {
            self.minutes += 1;
        } else {
            self.minutes = 0;
            self.increment_hours_by_1();
        }
    }

    fn increment_hours_by_1(&mut self) {
        if self.hours < 23 {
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

pub fn run_game_time() {
    let mut set_game_time = get_set_vars::get_game_time_from_file();
    let mut rng = rand::thread_rng();
    let instance_u32: u32 = rng.r#gen();
    set_game_time.instance = instance_u32;
    get_set_vars::set_game_time_to_file(&mut set_game_time);
    spawn(move || {
        loop {
            sleep(Duration::from_secs(1));
            let mut game_time = get_set_vars::get_game_time_from_file();
            if game_time.instance != instance_u32 {return}
            game_time.increment_seconds_by_1();
            get_set_vars::set_game_time_to_file(&mut game_time);
        }
    });
}

pub fn reset_game_time_to_file() {
    let game_time = &mut get_set_vars::get_game_time_from_file();
    let reset_game_time = &mut GameTime { days: 0, hours: 0, minutes: 0, seconds: 0, instance: game_time.instance };
    get_set_vars::set_game_time_to_file(reset_game_time);
}