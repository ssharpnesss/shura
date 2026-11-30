// Manual check: what the current player exposes as a cover.
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

fn main() -> windows::core::Result<()> {
    let s = Manager::RequestAsync()?.join()?.GetCurrentSession()?;
    println!("app={}", s.SourceAppUserModelId()?);
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    println!("title={}", p.Title()?);
    match p.Thumbnail() {
        Err(e) => println!("thumbnail: none ({e})"),
        Ok(t) => {
            let st = t.OpenReadAsync()?.join()?;
            println!("size={} type={:?}", st.Size()?, st.ContentType()?.to_string());
        }
    }
    Ok(())
}
