// Manual check: prints the current media state for a few seconds.
fn main() {
    shura_lib::media::spawn(|s, changed| {
        println!(
            "title={:?} artist={:?} playing={} art={} changed={changed}",
            s.title,
            s.artist,
            s.playing,
            s.art.as_ref().map(|a| a.len()).unwrap_or(0)
        );
    });
    std::thread::sleep(std::time::Duration::from_secs(4));
}
