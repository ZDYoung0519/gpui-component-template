use anyhow::{Context as _, Result};
use single_instance::SingleInstance;

/// Acquire a process-wide lock derived from Cargo's package name.
///
/// `Some` means this is the primary process. `None` means another copy is
/// already running and this process should exit before initializing GPUI.
pub fn acquire() -> Result<Option<SingleInstance>> {
    let lock_name = format!("{}-single-instance", env!("CARGO_PKG_NAME"));
    let instance = SingleInstance::new(&lock_name)
        .with_context(|| format!("could not create lock {lock_name:?}"))?;

    Ok(instance.is_single().then_some(instance))
}
