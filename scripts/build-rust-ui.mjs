import { execFileSync } from "node:child_process";
import { join } from "node:path";
const target = process.env.CARGO_TARGET_DIR ?? "rust-ui/target";
execFileSync("cargo", ["build", "--locked", "--manifest-path", "rust-ui/Cargo.toml", "--target-dir", target, "--target", "wasm32-unknown-unknown", "--release"], { stdio: "inherit" });
execFileSync("wasm-bindgen", [join(target, "wasm32-unknown-unknown/release/cykit_ui.wasm"), "--target", "web", "--out-dir", "src/rust-ui", "--out-name", "cykit_ui"], { stdio: "inherit" });
