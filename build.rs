fn main() {
    println!("cargo:rerun-if-changed=web-dist");
    println!("cargo:rerun-if-env-changed=ENQUADRAE_TWITCH_CLIENT_ID");
    tauri_build::build();
}
