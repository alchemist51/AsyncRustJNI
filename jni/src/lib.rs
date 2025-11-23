use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use tokio::time::{sleep, Duration};
use std::sync::OnceLock;

static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();

fn get_runtime() -> &'static tokio::runtime::Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap()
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
    get_runtime().spawn(async {
        for _i in 1..=5 {
            sleep(Duration::from_millis(100)).await;
            println!("Async task running: 100");
        }
        println!("Async task completed (5x100ms)!");
    });
    
    let output = env
        .new_string("Async task started (non-blocking)")
        .expect("Couldn't create java string!");
    
    output.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_org_example_RustJNI_longAsyncTask<'local>(
    env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    get_runtime().spawn(async {
        for _i in 1..=3 {
            sleep(Duration::from_millis(200)).await;
            println!("Async task running: 200");
        }
        println!("Long Async task running: 200");
        println!("Long async task completed (3x200ms)!");
    });
    
    let output = env
        .new_string("Long async task started (non-blocking)")
        .expect("Couldn't create java string!");
    
    output.into_raw()
}