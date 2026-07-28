# Mini Rathole From Scratch

> **使用 Rust 从零实现一个 Mini Rathole。**
>
> 本项目不是官方 `rathole` 的源码解析，而是一门完整的 Rust 网络编程实战课程。
>
> 我们将坚持**独立设计、独立实现、持续重构**，最终再阅读官方源码，对比架构设计，培养独立开发大型 Rust 网络项目的能力。

---

# 项目简介

本项目将从零开始，逐步实现一个功能接近 **rathole** 的网络代理程序。

整个开发过程中，我们不会阅读官方源码，而是完全依靠自己的设计和实现，一步一步构建整个系统。

项目不仅关注功能实现，更关注：

- 为什么这样设计？
- 为什么这样组织工程？
- 为什么这样划分模块？
- 为什么采用 Tokio？
- 为什么这样设计协议？

真正学习的是 **Rust 工程能力**，而不是简单完成一个 Demo。

---

# 学习目标

完成整个项目后，希望能够掌握以下能力：

## Rust 基础

- Rust 工程组织
- Cargo Workspace
- Module 管理
- Trait 设计
- 生命周期
- 所有权

---

## Rust 异步编程

- Tokio Runtime
- async / await
- Task
- Channel
- Pin
- Future

---

## 网络编程

- TCP
- UDP
- Socket
- 异步 IO
- 数据转发
- Buffer 管理

---

## 系统设计

- 网络代理架构
- 控制连接（Control Channel）
- 数据连接（Data Channel）
- 自定义协议设计
- 心跳机制
- 重连机制

---

## 工程实践

- 配置管理
- 日志系统
- 错误处理
- 优雅退出
- 模块拆分
- 工程重构
- 性能优化

---

# 学习理念

整个项目始终坚持以下理念：

## 理解，而不是复制

所有功能均由自己设计实现。

开发过程中不参考官方源码。

官方源码仅作为最终阶段的学习材料。

---

## 设计优先

编码之前：

先思考。

再设计。

最后实现。

---

## 工程优先

不仅要实现功能。

更要保证：

- 可维护
- 可扩展
- 可重构

---

## 一步一步完成

每次课程：

只学习一个核心知识点。

保持稳定学习节奏。

---

## 持续优化

项目不是一次完成。

随着学习深入：

不断重构。

不断优化。

不断改进。

---

# 学习路线

整个项目分为五个阶段。

## Phase 1：Rust 网络基础

学习：

- Cargo Workspace
- Tokio
- Async
- TCP
- Echo Server

---

## Phase 2：控制连接

学习：

- Message Protocol
- Control Connection
- Heartbeat
- Authentication
- Reconnect

---

## Phase 3：数据代理

学习：

- TCP Proxy
- Bidirectional Copy
- Service Manager
- 多 Service
- Port Mapping

---

## Phase 4：高级功能

学习：

- UDP Proxy
- TLS
- 热更新
- 日志系统
- 优雅退出
- 性能优化

---

## Phase 5：架构复盘

阅读官方 **rathole** 源码。

重点分析：

- 为什么这样设计？
- 为什么采用这种架构？
- 与自己的实现有哪些差异？
- 哪些地方值得借鉴？

---

# 项目目录

```text
mini-rathole-from-scratch/

├── README.md                 # 项目介绍
├── LEARNING_STATE.md         # 当前项目状态（SSOT）
├── PROMPT.md                # AI 协作规范
│
├── docs/                    # 每日课程
│   ├── 01_workspace.md
│   ├── 02_tokio_runtime.md
│   └── ...
│
├── diagrams/                # 架构图
│
├── configs/                 # 配置文件
│
├── examples/                # 示例代码
│
├── crates/
│   ├── common/
│   ├── server/
│   └── client/
│
├── Cargo.toml
└── .gitignore
```

---

# 文档说明

整个项目由三个核心文档组成。

| 文件 | 说明 |
|------|------|
| README.md | 项目介绍、学习路线 |
| LEARNING_STATE.md | 当前项目状态（唯一真实状态来源） |
| PROMPT.md | AI 协作规范 |

除此之外：

```text
docs/
```

保存每天的课程内容。

例如：

```text
docs/

01_workspace.md

02_tokio_runtime.md

03_tcp_listener.md
```

每一节课程对应一个独立文档。

---

# 每日学习流程

整个项目遵循固定开发流程。

```text
阅读 README.md
        │
        ▼
阅读 LEARNING_STATE.md
        │
        ▼
查看最新代码
        │
        ▼
Code Review
        │
        ▼
规划本节课程
        │
        ▼
架构设计
        │
        ▼
开始编码
        │
        ▼
Git Commit
        │
        ▼
更新 LEARNING_STATE.md
        │
        ▼
结束
```

整个流程保持一致。

---

# Git Commit 规范

建议：

每完成一个 Lesson：

进行一次 Commit。

格式：

```text
lesson01:init workspace

lesson02:add tokio runtime

lesson03:implement tcp listener
```

整个 Git History 将完整记录整个学习过程。

---

# 每日课程结构

每节课程保持统一格式。

```text
Lesson XX

今日目标

为什么学习这个知识

理论知识

架构设计

数据流分析

开始实现

完整代码

源码逐行讲解

为什么这样设计

为什么不用其它方案

今日总结

今日练习

下一节预告
```

所有课程均采用统一风格。

---

# 项目特色

与普通教程不同，本项目更关注：

✅ 为什么这样设计

✅ 为什么采用 Tokio

✅ 为什么这样组织工程

✅ 为什么这样拆分模块

✅ 为什么不用其它方案

培养的是：

**工程思维。**

而不仅仅是：

**API 使用能力。**

---

# 项目最终成果

整个项目完成以后，将得到：

- 一个完整的 Mini Rathole
- 一个完整的 Rust Workspace 工程
- 一套完整的 Rust 网络编程课程
- 每日课程文档
- 完整 Git Commit History
- 完整架构设计文档
- 官方源码对比分析

更重要的是：

具备独立开发 Rust 网络项目的能力。

---

# 致谢

本项目受到优秀开源项目 **rathole** 的设计思想启发。

整个项目坚持独立设计、独立实现，仅用于学习 Rust 网络编程、异步编程与工程实践。

开发过程中不会参考官方源码实现，所有代码均从零开始编写。

---

# License

本项目采用 **MIT License**。

欢迎学习、交流、Fork 与共同改进。

如果本项目能够帮助你学习 Rust 网络编程，请点一个 ⭐ 支持一下。
````