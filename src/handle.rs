use std::fs;

fn run_file(file_path: String){
    if let Ok(file_string) = fs::read_to_string(file_path) {
        println!("File content {:}", file_string)
    } else {
        println!("File not found")
    }
}

fn run(file_content: String){}

fn run_prompt(){
    println!("run_prompt")

}

pub fn handle_start(args: Vec<String>){
    dbg!(&args);
    if args.len() > 1{
        println!("Usage: syuehada [script]")
    } else if args.len() == 1 {
        run_file(String::from(&args[0]))
    } else {
        run_prompt()
    }
}