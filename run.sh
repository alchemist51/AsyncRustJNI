#!/bin/bash

echo "Building Rust library..."
cd jni && cargo build --release && cd ..

echo "Creating resources directory..."
mkdir -p src/main/resources

echo "Copying native library..."
cp jni/target/release/libasync_rust_jni.dylib src/main/resources/

echo "Compiling Java..."
javac -d target/classes src/main/java/org/example/*.java

echo "Running application..."
java -cp target/classes:src/main/resources -Djava.library.path=src/main/resources org.example.Main