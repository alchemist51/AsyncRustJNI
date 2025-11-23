# AsyncRustJNI

A Java project demonstrating Rust JNI integration with async capabilities.

## Prerequisites

- Java 23
- Rust (install from https://rustup.rs/)

## Building

```bash
bash run.sh
```

## Project Structure

- `jni/src/lib.rs` - Rust JNI implementation
- `jni/Cargo.toml` - Rust dependencies
- `src/main/java/org/example/RustJNI.java` - Java native method declarations
- `src/main/java/org/example/Main.java` - Main application
- `run.sh` - Build and run script