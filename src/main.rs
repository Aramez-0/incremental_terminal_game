use std::time::Duration;
use std::thread::{sleep};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rand::Rng;
use clearscreen::clear;
use std::io::{self, Write};
use std::fs::{read_to_string, write};
pub mod game_time;
pub mod shapes;

pub struct BoardVars {
    length: i32,
    width: i32,
    items: Vec<BoardItem>,
}

impl BoardVars {
    fn add_item(&mut self, item: BoardItem) {
        self.items.push(item);
    }
}

pub struct BoardItem {
    current_pos: (i32, i32),
    target_pos: (i32, i32),
    character: char,
    completed: bool,
}

impl BoardItem {
    fn is_at_target_pos(&self) -> bool {
        if self.current_pos.0 == self.target_pos.0 && self.current_pos.1 == self.target_pos.1 {
            true
        } else {
            false
        }
    }

    fn is_same_pos(&self, pos: (i32, i32)) -> bool {
        if self.current_pos.0 == pos.0 && self.current_pos.1 == pos.1 {
            true
        } else {
            false
        }
    }

    fn move_current_pos_down(&mut self, board_length: i32) {
        if self.current_pos.0 < board_length - 1 && self.current_pos.0 < self.target_pos.0 {
            self.current_pos.0 += 1;
        }
    }

    fn completed(&mut self) -> bool {
        if self.is_at_target_pos() && !self.completed {
            self.completed = true;
            true
        } else {
            false
        }
    }

    fn new(character: char, target_pos: (i32, i32)) -> BoardItem{
        BoardItem {
            character,
            target_pos,
            current_pos: (0, target_pos.1),
            completed: false,
        }
    }
}

fn change_text_foreground_color(new_color: &str) -> &str {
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

fn change_text_background_color(new_color: &str) -> &str {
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

fn get_i32_from_file(file_path: &str) -> i32 {
    let file_contents = read_to_string(file_path).expect(file_path);
    let parsed_file_conents = file_contents.parse::<i32>().unwrap();
    parsed_file_conents
}

fn get_bool_from_file(file_path: &str) -> bool {
    let file_contents = read_to_string(file_path).expect(file_path);
    let parsed_file_conents = if file_contents == "true" {
        true
    } else {
        false
    };
    parsed_file_conents
}

fn get_points_from_file() -> i32 {
    get_i32_from_file("./save_data/points.txt")
}

fn set_points_to_file(value: i32) {
    write("./save_data/points.txt", value.to_string())
      .expect("could not write to ./save_data/points.txt");
}

fn get_total_gained_points_from_file() -> i32 {
    get_i32_from_file("./save_data/total_gained_points.txt")
}

fn set_total_gained_points_to_file(value: i32) {
    write("./save_data/total_gained_points.txt", value.to_string())
      .expect("could not write to ./save_data/total_gained_points.txt");
}

fn get_wait_board_print_reduction_from_file() -> i32 {
    get_i32_from_file("./save_data/wait_board_print_reduction.txt")
}

fn set_wait_board_print_reduction_to_file(value: i32) {
    write("./save_data/wait_board_print_reduction.txt", value.to_string())
      .expect("could not write to ./save_data/wait_board_print_reduction.txt");
}

fn get_clear_screen_from_file() -> bool {
    get_bool_from_file("./save_data/clear_screen.txt")
}

fn set_clear_screen_to_file(value: bool) {
    write("./save_data/clear_screen.txt", value.to_string())
      .expect("could not write to ./save_data/clear_screen.txt");
}

fn get_text_foreground_color_from_file() -> String {
    read_to_string("./save_data/text_foreground_color.txt")
        .expect("could not read from ./save_data/text_foreground_color.txt")
}

fn set_text_foreground_color_to_file(value: &str) {
    let new_color = change_text_foreground_color(value);
    if new_color != "no" {
        write("./save_data/text_foreground_color.txt", new_color.to_string())
        .expect("could not write to ./save_data/text_foreground_color.txt");
    }
}

fn get_text_background_color_from_file() -> String {
    read_to_string("./save_data/text_background_color.txt")
        .expect("could not read from ./save_data/text_background_color.txt")
}

fn set_text_background_color_to_file(value: &str) {
    let new_color = change_text_background_color(value);
    if new_color != "no" {
        write("./save_data/text_background_color.txt", new_color.to_string())
        .expect("could not write to ./save_data/text_background_color.txt");
    }
}

fn main() {
    game_time::run_game_time();
    help_scene();
}

fn print_board(board: &mut BoardVars) {
    for l in 0..board.length {
        for w in 0..board.width {
            let character_to_print = || -> char {
                for i in 0..board.items.len() {
                    if board.items[i].is_same_pos((l, w)) {
                        return board.items[i].character;
                    }
                }
                '#'
            };
            print!("{}", give_str_color_code(format!("{}", character_to_print()).as_str()));
        }
        println!();
    }
}

fn board_scene() {
    let mut rng = rand::thread_rng();
    let instance_i32: i32 = rng.r#gen();
    let instance_string = instance_i32.to_string();
    write("./save_data/board_scene_instance.txt", &instance_string).expect("could not write to ./save_data/board_scene_instance.txt");
    let mut board = BoardVars {
        length: 15,
        width: 30,
        items: Vec::new(),
    };
    let mut rng = thread_rng();
    let random_file_path = shapes::get_owned_shapes_directories().choose(&mut rng).unwrap().clone();
    let mut shape = shapes::new_shape(random_file_path);
    shape.next(&mut board);
    loop {
        let instance_string_from_file = read_to_string("./save_data/board_scene_instance.txt")
            .expect("could not read from ./save_data/board_scene_instance.txt");
        if instance_string_from_file != instance_string {
            println!("Detected more than one instance of board_scene open at a time. closing this one");
            return
        }
        if get_clear_screen_from_file() {clear().expect("failed to clear screen");}
        println!("{}", get_points_from_file());
        print_board(&mut board);
        let mut spawn_next =  0;
        for item in &mut *board.items {
            item.move_current_pos_down(board.length);
            if item.completed() {
                spawn_next += 1;
            }
        }
        if spawn_next > 0 {
            for _i in 0..spawn_next {
                if !shape.next(&mut board) {
                    set_points_to_file(get_points_from_file() + shape.point_payout);
                    set_total_gained_points_to_file(get_total_gained_points_from_file() + shape.point_payout);
                    board_scene();
                }
            }
        }
        sleep(Duration::from_millis(1000 - (get_wait_board_print_reduction_from_file() as u64 - 1)));
    }
}

fn handle_user_input() {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();
    
    match user_input.as_str() {
        "go" => {board_scene(); return},
        "shop" => {shop_scene(); return},
        "help" => {help_scene(); return},
        "stats" => {stats_scene(); return},
        "reset_save" => {reset_save_to_default()},
        "exit" => {return},
        _ => {},
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    set_clear_screen_to_file(true);
                } else if value == "false" {
                    set_clear_screen_to_file(false);
                }
            },
            "text_color" => {
                set_text_foreground_color_to_file(value);
            },
            "text_background_color" => {
                set_text_background_color_to_file(value);
            },
            _ => {},
        }
    }
    help_scene();
}

fn shop_scene() {
    if get_clear_screen_from_file() {clear().expect("failed to clear screen");}

    println!("{}", give_str_color_code("Type the number corresponding to the shop item you want to buy to purchase it"));
    println!("{}", give_str_color_code(format!("Points: {}", get_points_from_file()).as_str()));
    println!("{}", give_str_color_code(format!("1 - Reduce wait_board_print time: {}", get_wait_board_print_reduction_from_file() * 10).as_str()));
    println!("{}", give_str_color_code("Shapes"));
    let shapes_vec = shapes::get_unowned_shapes_directory_name_points();
    for i in 0..shapes_vec.len() {
        let split_file_extension_shape_name: Vec<&str> = shapes_vec[i].1.split('.').collect();
        println!("{}", give_str_color_code(format!("{} - {}: {}", i + 2, split_file_extension_shape_name[0], shapes_vec[i].2 * 2).as_str()));
    }

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();
    
    match user_input.as_str() {
        "go" => {board_scene(); return},
        "shop" => {shop_scene(); return},
        "help" => {help_scene(); return},
        "stats" => {stats_scene(); return},
        "reset_save" => {reset_save_to_default()},
        "exit" => {return},
        "1" => {if get_points_from_file() >= get_wait_board_print_reduction_from_file() * 10 {
            set_points_to_file(get_points_from_file() - get_wait_board_print_reduction_from_file() * 10);
            set_wait_board_print_reduction_to_file(get_wait_board_print_reduction_from_file() + 10);
        }}
        _ => {},
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    set_clear_screen_to_file(true);
                } else if value == "false" {
                    set_clear_screen_to_file(false);
                }
            },
            "text_color" => {
                set_text_foreground_color_to_file(value);
            },
            "text_background_color" => {
                set_text_background_color_to_file(value);
            },
            _ => {},
        }
    }

    for j in 0..shapes_vec.len() {
        if user_input == (j + 2).to_string() && get_points_from_file() >= shapes_vec[j].2 * 2 {
            set_points_to_file(get_points_from_file() - shapes_vec[j].2 * 2);
            let file_path = format!("./shape_files/{}/shape_data.txt", shapes_vec[j].0);
            let file_path_expect = format!("./shape_files/{}/shape_data.txt", shapes_vec[j].0);
            let shape_data_write = format!("name={}\npoints={}\nowned=true", shapes_vec[j].1, shapes_vec[j].2);
            write(file_path, shape_data_write.as_bytes()).expect(&file_path_expect);
            break
        }
    }
    
    shop_scene();
}

fn help_scene() {
    if get_clear_screen_from_file() {clear().expect("failed to clear screen");}
    println!("{}", give_str_color_code("type 'shop' to enter the shop"));
    println!("{}", give_str_color_code("type 'help' to enter this interface"));
    println!("{}", give_str_color_code("type 'exit' to exit the program"));
    println!("{}", give_str_color_code("type 'stats' to enter stats interface"));
    println!("{}", give_str_color_code("type 'reset_save' to reset all saved data"));
    println!("{}", give_str_color_code("type 'go' to start game. saves automatically. ctrl+C to exit. will have to re-run game"));
    println!("{}", give_str_color_code("type 'clear_screen=value'; with value being true or false to change if the screen should clear"));
    println!("{}", give_str_color_code("type 'text_color=value'; with value being black, red, green, yellow, blue, magenta, cyan, white or default to change text color"));
    println!("{}", give_str_color_code("type 'text_background_color=value'; with value being the same as text_color to change text background color"));
    handle_user_input();
}

fn stats_scene() {
    if get_clear_screen_from_file() {clear().expect("failed to clear screen");}

    println!("{}", give_str_color_code(format!("Points: {}", get_points_from_file()).as_str()));
    
    println!("{}", give_str_color_code(format!("Total points earned: {}", get_total_gained_points_from_file()).as_str()));
    
    print!("{}", give_str_color_code("Owned shapes: "));
    for name in shapes::get_owned_shapes_directories() {
        print!("{}", give_str_color_code(format!("{}, ", name).as_str()));
    }
    println!();

    let time_played = game_time::get_game_time_from_file();
    println!("{}", give_str_color_code(format!("Days: {} Hours: {} Minutes: {}", time_played.days, time_played.hours, time_played.minutes).as_str()));

    handle_user_input();
}

fn reset_save_to_default() {
    print!("{}", give_str_color_code("Are you sure you want to reset all save data? Type 'yes' to confirm: "));
    io::stdout().flush().unwrap();
    
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let user_input = input.trim().to_lowercase();

    if user_input == "yes" {
        write("./save_data/total_gained_points.txt", "0".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/points.txt", "0".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/wait_board_print.txt", "1000".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/wait_board_print_reduction.txt", "1".as_bytes()).expect("failed to write to file in reset_save_to_default");
        write("./save_data/clear_screen.txt", "false").expect("failed to write to file in reset_save_to_default");
        let shape_directories = read_to_string("./shape_files/shape_directories.txt").expect("./shape_files/shapes_directories.txt");
        for directory in shape_directories.lines() {
            if directory.trim() == "" {continue}
            if directory == "circle" {continue}
            let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data_expect_msg = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data = read_to_string(shape_data_path).expect(&shape_data_expect_msg);
            let mut shape_name = "";
            let mut shape_points = "";
            for line in shape_data.lines() {
                let trimmed_line = line.trim();
                if trimmed_line == "" {continue}
                let split_trimmed_line: Vec<&str> = trimmed_line.split('=').collect();
                let (key, value) = (split_trimmed_line[0], split_trimmed_line[1]);
                match key {
                    "name" => {shape_name = value;}
                    "points" => {shape_points = value;}
                    _ => {}
                }
            }
            let write_contents = format!("name={}\npoints={}\nowned=false", shape_name, shape_points);
            write(shape_data_expect_msg, write_contents).expect("could not write to file in reset_save_to_default");
        }
    }
    help_scene();
}

fn give_str_color_code(str: &str) -> String {
    format!("\x1b[{};{}m{}\x1b[0m", get_text_foreground_color_from_file(), get_text_background_color_from_file(), str)
}