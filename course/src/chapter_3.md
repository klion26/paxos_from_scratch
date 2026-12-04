# Simunate network

我们已经实现了 Acceptor 和 Proposer，至此 Paxos 的雏形已经搭建完毕。本节我们将实现一套模拟框架，在这套框架中我们将以「上帝视角」将 Acceptor 和 Proposer 结合起来，并在 Acceptor/Proposer 的通信中以不同的概率插入不同类型的消息，用于模拟真实世界中可能的情况。

## 流程

在当前模拟框架中，我们将以一定的概率模拟如下操作，后续会根据情况增加不同类型的消息
- 正常的消息发送
- 超时重试
- 丢包
- 重复发送
- 乱序

当前模拟网络将模拟 1000 轮，每轮会模拟 400 步，然后每一步会随机的挑选一个节点进行上述操作，最终检查整个集群的状态是否符合预期。

## 实现
学习者需要实现 proposer 中的核心逻辑，并通过所有测试

1. 执行 `cargo x copy-test --chapter 3` 将 ch3 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中 ch3 相关的注释解开
3. 实现 `paxos-learner-core/sim.rs` 中 ch3 的 TODO
4. 执行 `cargo test -p paoxs-learner-supplied-tests chapter_3` 进行测试，确保所有测试通过后进入下一节

## 附
1. 在 [Proposer](./chapter_2.md) 一节中我们有讲过如果 Proposer 在选值的时候如果选择最小序号的，以及永久选择自己的会有问题，可以尝试在现在的逻辑中进行修改，然后查看输出和日志
