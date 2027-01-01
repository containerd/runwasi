use anyhow::Result;
use containerd_shim::util::convert_to_any;
use protobuf::well_known_types::any::Any;

#[cfg(target_os = "linux")]
#[cfg_attr(feature = "tracing", tracing::instrument(level = "Debug"))]
pub fn get_metrics(pid: u32) -> Result<Any> {
    let metrics = containerd_shim::cgroup::collect_metrics(pid)?;

    let metrics = convert_to_any(Box::new(metrics))?;
    Ok(metrics)
}

#[cfg(not(target_os = "linux"))]
#[cfg_attr(feature = "tracing", tracing::instrument(level = "Debug"))]
pub fn get_metrics(_pid: u32) -> Result<Any> {
    let m = protobuf::well_known_types::any::Any::new();

    let metrics = convert_to_any(Box::new(m))?;
    Ok(metrics)
}
