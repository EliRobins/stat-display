fn main() {
    println!("cargo::rerun-if-changed=c_client");
    println!("cargo::rerun-if-changed=c_protocols");
    println!("cargo::rustc-link-lib=wayland-client");
    cc::Build::new()
        .flags(["-O3"])
        .files(["c_client/main.c", "c_client/client.c", "c_protocols/wlr-layer-shell-unstable-v1.c", "c_protocols/xdg-shell-protocol.c"])
        .compile("stat_display")
}
