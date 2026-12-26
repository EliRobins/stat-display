fn main() {
    //println!("cargo::rerun-if-changed=c_files");
    cc::Build::new()
        .flags(["-O3", "-lwayland-client"])
        .files(["c_client/main.c", "c_client/client.c", "c_protocols/wlr-layer-shell-unstable-v1.c", "c_protocols/xdg-shell-protocol.c"])
        .compile("stat_display")
}
