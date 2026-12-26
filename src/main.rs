mod branches;
mod commits;
mod gitignore;
mod helpers;
mod license;
mod operations;
mod remote;
fn main() {
    loop {
        operations::prompt();
    }
}
