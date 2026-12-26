fn main() {
    let paths = ["Icons/play.png".into(), "icons/exit.png".into()];
    for warning in assetguard::collisions(&paths) {
        println!("{warning}");
    }
}
