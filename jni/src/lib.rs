use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use tokio::time::{sleep, Duration};
use std::sync::OnceLock;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Runtime::new().unwrap()
    })
}

#[no_mangle]
pub extern "system" fn Java_org_example_RustJNI_hello<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    input: JString<'local>,
) -> jstring {
    let input: String = env
        .get_string(&input)
        .expect("Couldn't get java string!")
        .into();

    let output = format!("Hello from Rust, {}!", input);
    
    let output = env
        .new_string(output)
        .expect("Couldn't create java string!");
    
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_org_example_RustJNI_asyncTask<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let result = get_runtime().block_on(async {
        for _i in 1..=5 {
            sleep(Duration::from_millis(100)).await;
            println!("Async task running: 100");
        }
        "Async task completed (5x100ms)!".to_string()
    });
    
    let output = env
        .new_string(result)
        .expect("Couldn't create java string!");
    
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_org_example_RustJNI_longAsyncTask<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    let result = get_runtime().block_on(async {
        for _i in 1..=2 {
            sleep(Duration::from_millis(500)).await;
        }
        println!("Long Async task running: 500");
        "Long async task completed (2x500ms)!".to_string()
    });
    
    let output = env
        .new_string(result)
        .expect("Couldn't create java string!");
    
    output.into_raw()
}