use bash_tools;
use llm_providers;

fn main() {
    println!("{}", bash_tools::add(2, 3));
    println!("{}", llm_providers::add(3, 2));
}
