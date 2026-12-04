# Proposer leader

在之前的实现中，我们能够看到总共 1000 轮模拟，成功（选出 `chosen`) 的概率在 50% 左右，这个概率偏低，该如何优化呢？

## 流程

首先会议下 proposer 的流程

1. 每个 proposer 请求 `prepare`
2. 超过半数的 acceptor 同意后，请求 `accept` 进行提议
3. 超过半数的 acceptor 同意后，接受自己提议的值成为 `chosen`

在这个过程中，Proposer 可能并行运行，而且不同消息到达 acceptor 的顺序不一样，导致相互干扰，比如 proposer P1 的 `prepare` 流程被 P2 干扰后取消需要重新进行，P2 在 `accept` 阶段又被 P3 干扰导致需要重新进行全流程，如此循环往复...

针对上述流程，我们就希望能够有一个 propser leader 代表所有的 proposer 提议值，这样就不会相互干扰，如下图所示，其中实线的 proposer 是 leader，虚线的是非 leader，主要有 leader 进行提议，非 leader 仅在「怀疑」leader 已经掉线后会发起提议

![leader](pic/proposer_leader.png)

这样做了修改之后，能够避免掉 proposer 的相互干扰，总的成功率反而下降了，为什么呢？

因为现在有 proposer leader 之后，该 proposer 的成功失败会代表整轮的成功和失败，尤其是针对网络延迟等可能回复的情况，在之前的方案中误判影响的只是单个 proposer，还有其他 proposer 的流程可以继续，但是修改后的方案则会影响整轮的提议，需要重新进行。

针对上面的问题，我们可以针对网络延迟（也就是超时）的情况进行优化，也就是 proposer 已经发送 `accept` 请求后在等待回复时，如果超时了，则进行一定的等待。经过这样优化之后，整体的成功率会比最开始的方案成功率更高一些。

## 实现
1. 执行 `cargo x copy-test --chapter 6` 将 ch6 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs`, `paxos-learner-core/sim.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中 ch6 相关的注释解开
3. 实现 `paxos-learner-core/sim.rs` 中 ch6 的 TODO
4. 执行 `cargo test -p paoxs-learner-supplied-tests chapter_6` 进行测试，确保所有测试通过后进入下一节

## 附
1. 如果 proposer leader 有多个，而不是 1 个是否有影响呢？

<details class="answer">
<summary>点击查看答案</summary>

不影响，最差的情况就相当于没有选择 leader。

</details>

2. 在最后方案的优化中，是否能够进一步进行优化呢？

<details class="answer">
<summary>点击查看答案</summary>

可以，我们可以把所有处于非 IDEL 状态下的超时均进行一定时间的等待，修改之前的逻辑，然后对比如下几种情况

|  | 方案 | 成功率 |
| -- | -- | -- |
| 1 | 原始多 proposer 方案 | ? |
| 2 | proposer leader 方案 | ? |
| 3 | proposer leader 方案 + accept 超时等待 | ? |
| 4 | proposer leader 方案 + 多阶段超时等待 | ? |

</details>

