# Lesson 02 Tokio Runtime


## 学习目标

理解：

- Future
- async/await
- Tokio Runtime


---


## 1. async fn


async fn 不会立即执行。


例如：

task_one();


只是创建 Future。


真正执行：

task_one().await;


---


## 2. Future


Future 是一个表示未来计算结果的对象。


生命周期：

Future 创建

↓

Runtime poll (轮询,询问每个future是否准备就绪.就绪->执行)

↓

Future Pending(未就绪状态)

↓

Future Ready(就绪状态)


---


## 3. await


await:

- 驱动 Future
- 等待结果
- 允许 Runtime 调度其他任务


---


## 实验结论


同步调用：

task_one().await;
task_two().await;


执行顺序：

task1

↓

task2


后续使用 spawn 实现并发任务。