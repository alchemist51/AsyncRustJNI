package org.example;

import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class Main {
    private static final long startTime = System.currentTimeMillis();
    
    private static long getRelativeTime() {
        return System.currentTimeMillis() - startTime;
    }
    
    public static void main(String[] args) {
        try {
            ExecutorService executor = Executors.newSingleThreadExecutor();
            
            System.out.println("Starting tasks at: " + getRelativeTime());
            
            CompletableFuture<String> task1 = CompletableFuture.supplyAsync(() -> {
                System.out.println("Task 1 started at: " + getRelativeTime());
                String result = RustJNI.asyncTask();
                System.out.println("Task 1 completed at: " + getRelativeTime());
                return result;
            }, executor);
            
            CompletableFuture<String> task2 = CompletableFuture.supplyAsync(() -> {
                System.out.println("Task 2 started at: " + getRelativeTime());
                String result = RustJNI.longAsyncTask();
                System.out.println("Task 2 completed at: " + getRelativeTime());
                return result;
            }, executor);
            
            CompletableFuture.allOf(task1, task2).join();
            
            System.out.println(task1.get());
            System.out.println(task2.get());
            
            // Wait for spawned Rust tasks to complete
            Thread.sleep(2000);
            
            executor.shutdown();
        } catch (Exception e) {
            System.err.println("Error: " + e.getMessage());
        }
    }
}