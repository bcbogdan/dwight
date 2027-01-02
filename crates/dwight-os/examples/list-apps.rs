//! Lists the apps below `DWIGHT_APP_ROOTS`, with their IDs and the start of their versions.
//!
//! It refuses to list the real folders, because its output is meant to be shared.

use std::{env, error::Error};

use dwight_os::NativeApps;
use dwight_sdk::apps::InstalledApps;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    if !cfg!(debug_assertions) || env::var_os("DWIGHT_APP_ROOTS").is_none() {
        return Err("set DWIGHT_APP_ROOTS to a fixture folder and use a development build".into());
    }
    let native = NativeApps::new()?;
    let mut apps = native.list().await?;
    apps.sort_by(|a, b| (&a.name, &a.location).cmp(&(&b.name, &b.location)));
    for app in apps {
        let (id, version) = (app.target.id, app.target.version);
        println!("{id}  {version:?}  {}  {}", app.name, app.location);
    }
    let too_deep = native.folders_too_deep();
    if too_deep > 0 {
        println!("{too_deep} folders too far below a link were not searched");
    }
    Ok(())
}
