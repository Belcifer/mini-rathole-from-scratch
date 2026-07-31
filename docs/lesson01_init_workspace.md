# lesson01:项目准备

## 1.目录结构梳理
```yaml
mini-rathole-from-scratch(顶级目录,也是workspace):
  - assets:
  - crates:
      - client:
          - src:
              - main.rs
          - Cargo.toml
      - common:
          - src:
              - main.rs
          - Cargo.toml
      - server:
          - src:
              - main.rs
          - Cargo.toml
  - configs:
      - client.toml
      - server.toml
  - diagrams:
  - docs:
      - asserts:
      - lesson01_workspace.md
  - examples:
  - scripts:
  - Cargo.toml(workspace的依赖配置文件)
  - LEARNING_STATE.md(每日进度记录文件)
  - PROMPT.md(交给ai的提示词文件)
  - README.md(项目概述)
```
## 2.创建git仓库
> 用于提交每日进度

## 3.如何使用
> 本教程基于`chatgpt`对话进行学习的.
>
> 将对应的提示文件(LEARNING_STATE.md和PROMPT.md)以及你的git地址扔给AI之后,它会设计今日的课程,按要求完成即可.
>
> 每日学习完成之后需要更新LEARNING_STATE.md文件,代码提交git,同步学习进度,同时记录下次学习的内容.