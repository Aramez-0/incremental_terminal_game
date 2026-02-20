use std::io::{Error, ErrorKind};
use std::fs::{create_dir, read_to_string, write};
use std::cmp::min;
use crate::game_time::GameTime;

fn match_text_foreground_color(new_color: &str) -> &str {
    match new_color {
        "black" => {"30"},
        "red" => {"31"},
        "green" => {"32"},
        "yellow" => {"33"},
        "blue" => {"34"},
        "magenta" => {"35"},
        "cyan" => {"36"},
        "white" => {"37"},
        "default" => {"39"},
        _ => {"no"},
    }
}

fn match_text_background_color(new_color: &str) -> &str {
    match new_color {
        "black" => {"40"},
        "red" => {"41"},
        "green" => {"42"},
        "yellow" => {"43"},
        "blue" => {"44"},
        "magenta" => {"45"},
        "cyan" => {"46"},
        "white" => {"47"},
        "default" => {"49"},
        _ => {"no"},
    }
}

fn get_u32_from_file(file_path: &str) -> Result<u32, Error> {
    let file_contents = read_to_string(file_path)?;
    let parsed_file_conents = file_contents.parse::<u32>().unwrap();
    Ok(parsed_file_conents)
}

fn get_u64_from_file(file_path: &str) -> Result<u64, Error> {
    let file_contents = read_to_string(file_path)?;
    let parsed_file_conents = file_contents.parse::<u64>().unwrap();
    Ok(parsed_file_conents)
}

fn get_bool_from_file(file_path: &str) -> Result<bool, Error> {
    let file_contents = read_to_string(file_path)?;
    let parsed_file_conents = if file_contents == "true" {
        true
    } else {
        false
    };
    Ok(parsed_file_conents)
}

pub fn get_points_from_file() -> u64 {
    let result = get_u64_from_file("./save_data/points.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_points_to_file(0);
                    0
                },
                _ => {
                    eprintln!("Error reading from ./save_data/points.txt: {}", error);
                    0
                },
            }
        },
    }
}

pub fn set_points_to_file(value: u64) {
    let result = write("./save_data/points.txt", value.to_string());
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_points_to_file(value);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/points.txt: {}", error);
                }
            }
        },
    }
}

pub fn get_total_gained_points_from_file() -> u64 {
    let result = get_u64_from_file("./save_data/total_gained_points.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_total_gained_points_to_file(0);
                    0
                },
                _ => {
                    eprintln!("Error reading from ./save_data/total_gained_points.txt: {}", error);
                    0
                },
            }
        },
    }
}

pub fn set_total_gained_points_to_file(value: u64) {
    let result = write("./save_data/total_gained_points.txt", value.to_string());
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_total_gained_points_to_file(value);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/total_gained_points.txt: {}", error);
                }
            }
        },
    }
}

pub fn get_wait_board_print_reduction_from_file() -> u32 {
    let result = get_u32_from_file("./save_data/wait_board_print_reduction.txt");
    match result {
        Ok(value) => {
            min(value, 1001)
        },
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_wait_board_print_reduction_to_file(1);
                    1
                },
                _ => {
                    eprintln!("Error reading from ./save_data/wait_board_print_reduction.txt: {}", error);
                    1
                },
            }
        },
    }
}

pub fn set_wait_board_print_reduction_to_file(value: u32) {
    let result = write("./save_data/wait_board_print_reduction.txt", value.to_string());
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_wait_board_print_reduction_to_file(value);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/wait_board_print_reduction.txt: {}", error);
                }
            }
        },
    }
}

pub fn get_clear_screen_from_file() -> bool {
    let result = get_bool_from_file("./save_data/clear_screen.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_clear_screen_to_file(false);
                    false
                },
                _ => {
                    eprintln!("Error reading from ./save_data/clear_screen.txt: {}", error);
                    false
                },
            }
        },
    }
}

pub fn set_clear_screen_to_file(value: bool) {
    let result = write("./save_data/clear_screen.txt", value.to_string());
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_clear_screen_to_file(value);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/clear_screen.txt: {}", error);
                }
            }
        },
    }
}

pub fn get_text_foreground_color_from_file() -> String {
    let result = read_to_string("./save_data/text_foreground_color.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_text_foreground_color_to_file("39");
                    String::from("39")
                },
                _ => {
                    eprintln!("Error reading from ./save_data/text_foreground_color.txt: {}", error);
                    String::from("39")
                },
            }
        },
    }
}

pub fn set_text_foreground_color_to_file(value: &str) {
    let new_color = match_text_foreground_color(value);
    if new_color != "no" {
        let result = write("./save_data/text_foreground_color.txt", new_color.to_string());
        match result {
            Ok(_value) => {},
            Err(error) => {
                match error.kind() {
                    ErrorKind::NotFound => {
                        let save_data_dir = create_dir("./save_data");
                        match save_data_dir {
                            Ok(_value) => {set_text_foreground_color_to_file(value);},
                            Err(error) => {
                                eprintln!("Error creating ./save_data directory: {}", error);
                            },
                        }
                    }
                    _ => {
                        eprintln!("Error writing to ./save_data/text_foreground_color.txt: {}", error);
                    }
                }
            },
        }
    }
}

pub fn get_text_background_color_from_file() -> String {
    let result = read_to_string("./save_data/text_background_color.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_text_background_color_to_file("49");
                    String::from("49")
                },
                _ => {
                    eprintln!("Error reading from ./save_data/text_background_color.txt: {}", error);
                    String::from("49")
                },
            }
        },
    }
}

pub fn set_text_background_color_to_file(value: &str) {
    let new_color = match_text_background_color(value);
    if new_color != "no" {
        let result = write("./save_data/text_background_color.txt", new_color.to_string());
        match result {
            Ok(_value) => {},
            Err(error) => {
                match error.kind() {
                    ErrorKind::NotFound => {
                        let save_data_dir = create_dir("./save_data");
                        match save_data_dir {
                            Ok(_value) => {set_text_background_color_to_file(value);},
                            Err(error) => {
                                eprintln!("Error creating ./save_data directory: {}", error);
                            },
                        }
                    }
                    _ => {
                        eprintln!("Error writing to ./save_data/text_background_color.txt: {}", error);
                    }
                }
            },
        }
    }
}

pub fn get_board_scene_instance_from_file() -> u32 {
    let result = get_u32_from_file("./save_data/board_scene_instance.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_board_scene_instance_to_file(0);
                    0
                },
                _ => {
                    eprintln!("Error reading from ./save_data/board_scene_instance.txt: {}", error);
                    0
                },
            }
        },
    }
}

pub fn set_board_scene_instance_to_file(value: u32) {
    let result = write("./save_data/board_scene_instance.txt", value.to_string());
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_board_scene_instance_to_file(value);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/board_scene_instance.txt: {}", error);
                }
            }
        },
    }
}

pub fn get_from_file(file_path: &str) -> String {
    let result = read_to_string(file_path);
    match result {
        Ok(value) => {value},
        Err(error) => {
            eprintln!("Error reading from {}: {}", file_path, error);
            String::new()
        },
    }
}

pub fn set_to_file(file_path: &str, value: &[u8]) {
    let result = write(file_path, value);
    match result {
        Ok(_value) => {},
        Err(error) => {
            eprintln!("Error writing to {}: {}", file_path, error);
        },
    }
}

pub fn get_shape_directories_from_file() -> String {
    let result = read_to_string("./shape_files/shape_directories.txt");
    match result {
        Ok(value) => {value},
        Err(error) => {
            eprintln!("Error reading from ./shape_files/shape_directories.txt: {}", error);
            String::new()
        },
    }
}

// game_time stuff need default, creating save_data etc.

pub fn get_game_time_from_file() -> GameTime {
    let result = read_to_string("./save_data/game_time.txt");
    let mut days: u32 = 0;
    let mut hours: u32 = 0;
    let mut minutes: u32 = 0;
    let mut seconds: u32 = 0;
    let mut instance: u32 = 0;
    match result {
        Ok(value) => {
            for unit in value.lines() {
                let split_unit: Vec<&str> = unit.split('=').collect();
                let (key, value) = (split_unit[0], split_unit[1]);
                match key {
                    "days" => {days = value.parse::<u32>().unwrap()},
                    "hours" => {hours = value.parse::<u32>().unwrap()},
                    "minutes" => {minutes = value.parse::<u32>().unwrap()},
                    "seconds" => {seconds = value.parse::<u32>().unwrap()},
                    "instance" => {instance = value.parse::<u32>().unwrap()},
                    _ => {},
                }
            }
        },
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    set_game_time_to_file(&mut GameTime { days, hours, minutes, seconds, instance });
                },
                _ => {
                    eprintln!("Error reading from ./save_data/game_time.txt");
                }
            }
        },
    }
    GameTime { days, hours, minutes, seconds, instance }
}

pub fn set_game_time_to_file(game_time: & mut GameTime) {
    let game_time_string = format!(
        "days={}\nhours={}\nminutes={}\nseconds={}\ninstance={}", 
        game_time.days, game_time.hours, game_time.minutes, game_time.seconds, game_time.instance
    );
    let result = write("./save_data/game_time.txt", game_time_string);
    match result {
        Ok(_value) => {},
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    let save_data_dir = create_dir("./save_data");
                    match save_data_dir {
                        Ok(_value) => {set_game_time_to_file(game_time);},
                        Err(error) => {
                            eprintln!("Error creating ./save_data directory: {}", error);
                        },
                    }
                }
                _ => {
                    eprintln!("Error writing to ./save_data/game_time.txt: {}", error);
                }
            }
        },
    }
}
