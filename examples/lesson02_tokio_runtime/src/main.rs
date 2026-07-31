use tokio::time::{Duration, sleep};

async fn task_one() {
    println!("Task one start!");
    sleep(Duration::from_secs(1)).await;
    println!("Task one end!");
}

async fn task_two() {
    println!("Task two start!");
    sleep(Duration::from_secs(2)).await;
    println!("Task two end!");
}

async fn task_three() {
    println!("Task three start!");
    sleep(Duration::from_secs(1)).await;
    println!("Task three end!");
}

async fn task_four() {
    println!("Task four start!");
    sleep(Duration::from_secs(2)).await;
    println!("Task four end!");
}

#[tokio::main]
async fn main() {
    println!("main start!");

    // demo1:
    // 这里并没有启动对应的4个函数.
    // 只是创建了一个等待执行的对象,但是没有调用.
    // task_one();
    // task_two();
    // task_three();
    // task_four();

    // demo2:
    // 这里是同步执行,one --> two --> three --> four 顺序执行.上一个完成才执行下一个
    // task_one().await;
    // task_two().await;
    // task_three().await;
    // task_four().await;

    // demo3:
    // 加入等待时间再次测试:发现还是顺序执行,和demo3结果一样.
    // task_one().await;
    // task_two().await;
    // task_three().await;
    // task_four().await;

    // demo4:真正的并发执行,运行之后看一下效果,和之前的有什么不同
    tokio::task::spawn(task_one());
    tokio::task::spawn(task_two());
    tokio::task::spawn(task_three());
    tokio::task::spawn(task_four());

    println!("main end!");
}
