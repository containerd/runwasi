#[cfg(target_os = "linux")]
mod signals;

#[cfg(target_os = "linux")]
#[ctor::ctor(unsafe)]
fn init_zygote() {
    containerd_shimkit::zygote::Zygote::global();
}
