import { invoke as tauriInvoke } from "@tauri-apps/api/core";
// Transport only. Rendering, input state and notebook behavior live in Rust.
export function invoke(command, args) { return tauriInvoke(command, args); }
