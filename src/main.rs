use std::time::Duration;
use std::thread::sleep;
use rand::seq::SliceRandom;
use rand::{thread_rng, Rng};
use clearscreen::clear;
use std::io::{self, Write};
pub mod game_time;
pub mod shapes;
pub mod get_set_vars;

pub struct BoardVars {
    length: u32,
    width: u32,
    items: Vec<BoardItem>,
}

impl BoardVars {
    fn add_item(&mut self, item: BoardItem) {
        self.items.push(item);
    }
}

pub struct BoardItem {
    current_pos: (u32, u32),
    target_pos: (u32, u32),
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

    fn is_same_pos(&self, pos: (u32, u32)) -> bool {
        if self.current_pos.0 == pos.0 && self.current_pos.1 == pos.1 {
            true
        } else {
            false
        }
    }

    fn move_current_pos_down(&mut self, board_length: u32) {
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

    fn new(character: char, target_pos: (u32, u32)) -> BoardItem{
        BoardItem {
            character,
            target_pos,
            current_pos: (0, target_pos.1),
            completed: false,
        }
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
    let instance_u32: u32 = rng.r#gen();
    get_set_vars::set_board_scene_instance_to_file(instance_u32);
    let mut board = BoardVars {
        length: 15,
        width: 30,
        items: Vec::new(),
    };
    let mut rng = thread_rng();
    let random_file_path = shapes::get_owned_shapes_directories().choose(&mut rng).unwrap().clone();
    let mut shape = shapes::new_shape(random_file_path);
    board.length = shape.length;
    board.width = shape.width;
    shape.next(&mut board);
    loop {
        let instance_from_file = get_set_vars::get_board_scene_instance_from_file();
        if instance_from_file != instance_u32 {
            println!("Detected more than one instance of board_scene open at a time. closing this one");
            return;
        }
        if get_set_vars::get_clear_screen_from_file() {clear_screen();}
        println!("{}", give_str_color_code(get_set_vars::get_points_from_file().to_string().as_str()));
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
                    get_set_vars::set_points_to_file(get_set_vars::get_points_from_file() + (shape.point_payout) as u64);
                    get_set_vars::set_total_gained_points_to_file(get_set_vars::get_total_gained_points_from_file() + (shape.point_payout) as u64);
                    board_scene();
                }
            }
        }
        sleep(Duration::from_millis(1000 - (get_set_vars::get_wait_board_print_reduction_from_file() as u64 - 1)));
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
        "achievements" => {achievements_scene(); return},
        "achieve" => {achievements_scene(); return},
        "reset_save" => {reset_save_to_default();},
        "reset_preferences" => {reset_preferences_to_default();},
        "exit" => {return},
        _ => {},
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    get_set_vars::set_clear_screen_to_file(true);
                } else if value == "false" {
                    get_set_vars::set_clear_screen_to_file(false);
                }
            },
            "text_color" => {
                get_set_vars::set_text_foreground_color_to_file(value);
            },
            "text_background_color" => {
                get_set_vars::set_text_background_color_to_file(value);
            },
            _ => {},
        }
    }
    help_scene();
}

fn shop_scene() {
    if get_set_vars::get_clear_screen_from_file() {clear_screen();}

    print_seperator();

    println!("{}", give_str_color_code("Type the number corresponding to the shop item you want to buy to purchase it"));
    println!("{}", give_str_color_code(format!("Points: {}", get_set_vars::get_points_from_file()).as_str()));
    if get_set_vars::get_wait_board_print_reduction_from_file() < 1000 {
        println!("{}", give_str_color_code(format!("1 - Reduce wait_board_print time: {}", get_set_vars::get_wait_board_print_reduction_from_file() * 10).as_str()));
    }
    println!("{}", give_str_color_code("Shapes:"));
    let shapes_vec = shapes::get_unowned_shapes_directory_name_points();
    for i in 0..shapes_vec.len() {
        let split_file_extension_shape_name: Vec<&str> = shapes_vec[i].1.split('.').collect();
        println!(" {}", give_str_color_code(format!("{} - {}: {}", i + 2, split_file_extension_shape_name[0], shapes_vec[i].2 * 2).as_str()));
    }

    print_seperator();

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
        "achievements" => {achievements_scene(); return},
        "achieve" => {achievements_scene(); return},
        "reset_save" => {reset_save_to_default()},
        "reset_preferences" => {reset_preferences_to_default()},
        "exit" => {return},
        "1" => {
            let points = get_set_vars::get_points_from_file();
            let wait_board_print_reduction = get_set_vars::get_wait_board_print_reduction_from_file();
            if points >= (wait_board_print_reduction * 10) as u64 && wait_board_print_reduction < 1000 {
                get_set_vars::set_points_to_file(points - (wait_board_print_reduction * 10) as u64);
                get_set_vars::set_wait_board_print_reduction_to_file(wait_board_print_reduction + 10);
            }
        }
        _ => {},
    }

    if user_input.contains('=') {
        let split_user_input: Vec<&str> = user_input.split('=').collect();
        let (key, value) = (split_user_input[0], split_user_input[1]);
        match key {
            "clear_screen" => {
                if value == "true" {
                    get_set_vars::set_clear_screen_to_file(true);
                } else if value == "false" {
                    get_set_vars::set_clear_screen_to_file(false);
                }
            },
            "text_color" => {
                get_set_vars::set_text_foreground_color_to_file(value);
            },
            "text_background_color" => {
                get_set_vars::set_text_background_color_to_file(value);
            },
            _ => {},
        }
    }

    for j in 0..shapes_vec.len() {
        if user_input == (j + 2).to_string() && get_set_vars::get_points_from_file() >= (shapes_vec[j].2 * 2) as u64{
            get_set_vars::set_points_to_file(get_set_vars::get_points_from_file()- (shapes_vec[j].2 * 2) as u64);
            let file_path = format!("./shape_files/{}/shape_data.txt", shapes_vec[j].0);
            let shape_data_write = format!("name={}\npoints={}\nowned=true", shapes_vec[j].1, shapes_vec[j].2);
            get_set_vars::set_to_file(file_path.as_str(), shape_data_write.as_bytes());
            break
        }
    }

    shop_scene();
}

fn help_scene() {
    print_seperator();
    if get_set_vars::get_clear_screen_from_file() {clear_screen();}
    println!("{}", give_str_color_code("type 'shop' to enter the shop"));
    println!("{}", give_str_color_code("type 'help' to enter this interface"));
    println!("{}", give_str_color_code("type 'stats' to enter stats interface"));
    println!("{}", give_str_color_code("type 'achievements or achieve to enter achievements interface"));
    println!("{}", give_str_color_code("type 'exit' to exit the program"));
    println!("{}", give_str_color_code("type 'reset_save' to reset all saved data"));
    println!("{}", give_str_color_code("type 'reset_preferences' to reset all preferences. e.g. text color and clear screen value"));
    println!("{}", give_str_color_code("type 'go' to start game. saves automatically. ctrl+C to exit. will have to re-run game"));
    println!("{}", give_str_color_code("type 'clear_screen=value'; with value being true or false to change if the screen should clear"));
    println!("{}", give_str_color_code("type 'text_color=value'; with value being black, red, green, yellow, blue, magenta, cyan, white or default to change text color"));
    println!("{}", give_str_color_code("type 'text_background_color=value'; with value having the same options as text_color to change text background color"));
    print_seperator();
    handle_user_input();
}

fn stats_scene() {
    if get_set_vars::get_clear_screen_from_file() {clear_screen();}

    print_seperator();

    println!("{}", give_str_color_code(format!("Points:\n {}", get_set_vars::get_points_from_file()).as_str()));
    
    println!("{}", give_str_color_code(format!("Total Gained Points:\n {}", get_set_vars::get_total_gained_points_from_file()).as_str()));
    
    println!("{}", give_str_color_code("Owned Shapes:"));
    for name in shapes::get_owned_shapes_directories() {
        print!("{}", give_str_color_code(format!(" {},\n", name).as_str()));
    }

    let time_played = get_set_vars::get_game_time_from_file();
    println!("{}", give_str_color_code("Time Played:"));
    println!("{}", give_str_color_code(
        format!(" Days: {}\n Hours: {}\n Minutes: {}\n Seconds: {}",
         time_played.days, time_played.hours, time_played.minutes, time_played.seconds)
         .as_str()));

    print_seperator();

    handle_user_input();
}

fn achievements_scene() {
    print_seperator();
    
    println!("{}", give_str_color_code("Achievements: "));

    if get_set_vars::get_points_from_file() > get_set_vars::get_total_gained_points_from_file() as u64 {
        println!("{}", give_str_color_code("Cheating?: Obtained by having more Points than Total Gained Points"));
    }

    print_seperator();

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
        get_set_vars::set_total_gained_points_to_file(0);
        get_set_vars::set_points_to_file(0);
        get_set_vars::set_wait_board_print_reduction_to_file(1);
        game_time::reset_game_time_to_file();
        let shape_directories = get_set_vars::get_shape_directories_from_file();
        for directory in shape_directories.lines() {
            if directory.trim() == "" {continue}
            if directory == "circle" {continue}
            let shape_data_path = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data_expect_msg = format!("./shape_files/{}/shape_data.txt", directory);
            let shape_data = get_set_vars::get_from_file(shape_data_path.as_str());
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
            get_set_vars::set_to_file(shape_data_expect_msg.as_str(), write_contents.as_bytes());
        }
    }
}

fn reset_preferences_to_default() {
    get_set_vars::set_clear_screen_to_file(false);
    get_set_vars::set_text_foreground_color_to_file("default");
    get_set_vars::set_text_background_color_to_file("default");
}

fn give_str_color_code(str: &str) -> String {
    format!("\x1b[{};{}m{}\x1b[0m", get_set_vars::get_text_foreground_color_from_file(), get_set_vars::get_text_background_color_from_file(), str)
}

fn clear_screen() {
    let clear_result = clear();
    match clear_result {
        Ok(_value) => {},
        Err(error) => {
            eprintln!("Error clearing screen: {}", error)
        }
    }
}

fn print_seperator() {
    println!("{}", give_str_color_code("--------------------------------------------------"));
}