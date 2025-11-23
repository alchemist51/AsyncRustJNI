package org.example;

public class RustJNI {
    static {
        System.loadLibrary("async_rust_jni");
    }

    public static native String hello(String input);
    public static native String asyncTask();
    public static native String longAsyncTask();
}