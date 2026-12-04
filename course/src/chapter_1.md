# Acceptor

Acceptor 负责接受或者拒绝 Propser 的提议，在分布式环境中，多个 Proposer 可能会同时进行提议，并且可能提议不同的值，他们的消息达到顺序完全无法预测，不同的 Acceptor 接受到的值的顺序可能完全不一样。

比如 Acceptor1 先接受到 Proposer1 的请求；Acceptor2 先接受到 Proposer2 的请求，Acceptor3 先接受到 Proposer3 的请求...

另外每个 Proposer 可能在系统全局达成一致之前会有多次请求提议（之前的请求被某些 Acceptor 拒绝），因此需要将这些进行区分，在 Paxos 中使用 `(round, id)` 组合进行表示 -- 其中 round 表示序号，id 表示 Proposer 的身份。只有 (round, id) 完全一致才是同一个节点在同一个轮次的请求。

## 流程
在每个 Paxos 中每个 Acceptor 会记录两个信息: 
- `promised: round` 已经见过的最大序号，如果有 Proposer 以小于 `proposed` 的序号请求则拒绝
- `accepted: (round, id)` 表示已经接受的序号和值

`promised` 的更新逻辑如下
- 初始化为 0
- 接受到 Proposer 的 prepare 请求
  - 如果 prepare 的 `req_round` 大于当前 `promised` 则更新 `promised` 且返回成功 
    - `req_round` 从 1 开始，因此未初始化的情况也有此 case 处理
  - 如果 prepare 的 `req_round` <= `promised` 则拒绝，并同步其当前的 `promised` 信息

`accepted` 的更新逻辑如下
- `accepted` 初始化为空
- 接受到 Proposer 的 accept 请求
  - 如果请求的 `req_round` 不小于当前 `promised` 则更新 `promised` 以及 `accepted`
  - 如果请求的 `req_round` 小于当前 `promised` 则拒绝，并通知当前的 `promised` 值

后面介绍了 Proposer 的逻辑后，会整体分析为啥这样可以满足 Paxos 的 safety 和 liveness 两条要求。

### 事实上的一致

在 Paxos 中有一个概念 - chosen，也就是超过半数的 Acceptor 接受了同样值 -- `((round, id), value)`，这种情况下 `value` 就成为了事实上的一致，这个和其他节点是否知晓无关。在正常的 Paxos 系统中，保证
- 一定能选出一个 chosen
- chosen 一定是某个 Proposer 提议的
- 一旦 chosen 出现就不会发生变化

## 实现

本节需要在 acceptor.rs 中实现 Acceptor 的两个逻辑，并通过相关测试。

具体步骤
1. 执行 `cargo x copy-test --chapter 1` 将 ch1 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中标记为 ch1 的注释解开。
3. 实现 `paxos-leaner-core/src/acceptor.rs` 中的 TODO
4. 执行 `cargo test -p paxos-learner-supplied-tests chapter_1` 进行测试，确保所有测试后进入下一节


## 附加问题

1. 假设 N 是 Acceptor 的数目, 至少 k 个节点同意才进行下一轮，那么 N = 3 的时候 k 是多少，对于一般的 N，k 是一个怎么关于 N 的函数
<details class="answer">
<summary> 点击查看参考答案 </summary>

N = 3 的时候，k = 2

对于一般的 N 和 k, 满足 `k = N/2 + 1`

</details>

2. 上面我们直接用了「超半数」接受后成为 chosen，那是否有「超半数」之外的其他方案，不同方案都有什么优劣？

> [!NOTE]
> 只有任意两次回复集合都有交集的情况下(Proposer 收集到一个集合中所有 Acceptor 的回复才会进行下一步)，才能知晓其他 Proposer 的提议值

<details class="answer">
<summary> 点击查看参考答案 </summary>

下面两种方案也可以满足 Paxos 的 safety 和 liveness 要求，但是这些方案不如「超过半数」简单以及能够容忍更多失败的节点

1. 每次的回复都需要有 id = 1 的节点存在
2. 任意两次都有交集，但是其他的没有交集，比如  (1, 2), (2, 3), (3, 2, 1)

</details>

3. 为啥 `promised` 更新的时候，需要保证 `>`，而 accept 更新的时候则是 `>=` 即可
<details class="answer">
<summary>点击查看答案</summary>

1. 首先 Acceptor 不能接受比 `promised` 更小的序号，因为这个是「历史」请求，另外如果接受序号一样的，那么会更复杂一些，需要区分这些序号是否来自于同一个 id 还是不同的 id，而所有的 id 使用不同的序号之后，序号就可以一定程度代表 id，同样的序号一定来自同一个 id
2. `accepted` 的更新则主要有同一个 Proposer 进行，他们会使用同样的 `round`，如果这里使用 `>` 将导致所有的 accept 请求都无法成功处理，影响整个系统的 liveness

</details>

<div class="hidden">This will not be seen.</div>
