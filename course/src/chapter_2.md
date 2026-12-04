# Proposer

在 Paxos 中 Proposer 负责向 Acceptor 提议值，由于没有全局节点的存在，在提议值之前需要先了解现在的情况。整体分为两个阶段:
- `prepare`: 询问所有 Acceptor 的情况，获取当前系统中见过的最大序号，以及 Acceptor 接受过的值
- `accept`: 结合 `prepare` 阶段的信息进行提议

在 prepare/accept 阶段整体系统可能处于
- 所有 Acceptor 还没有接受过任何 Proposer 的 `prepare` 请求
- (部分/所有）Acceptor 接受过 Proposer 的 `prepare` 请求，还没有接受过 Proposer 的 `accept` 提议
- 小于半数 Acceptor 接受过 Proposer 的提议
- 超过半数 Acceptor 接受过 Proposer 的提议

Paxos 需要保证在所有情况都满足 `safety` 和 `liveness`。

## 流程

Proposer 的状态有如下几种
- `Idle`：还未开始进行 prepare
- `Preparing`: 表示已经向 Acceptor 发起请求，如果收到足够的回复则会向 Acceptor 发起 accept 请求
- `Accepting`: 表示已经向 Acceptor 发起 accept 请求，如果收到超过半数的 Acceptor 的接受回复，则会转到 Chosen
- `Chosen`: 表示自己的提议已经被超过半数 Acceptor 接受

![flow](pic/proposer_flow.png)

下面将介绍 `prepare` 和 `accept` 阶段 Proposer 需要怎么做

Proposer 首先询问所有的 Acceptor 自己将以 `self_round` 为序号提议值，Acceptor 会有不同的回复
- 拒绝，并告知当前自己见过的最高序号 max_seen_round
- 接受，并告知当前自己可能已经接受的值

### `prepare` 和 `accept` 公共流程
针对拒绝回复
- 如果拒绝的是当前 `prepare`/`accept` 请求，Proposer 会更新自己记录的 `max_seen_round`，并以最新的 `max_seen_round` + 1 为序号进行下一轮 `prepare` 请求
- 如果拒绝的不是当前 `prepare`/`accept` 请求，Propser 忽略

针对接受回复
- 如果接受的是当前 `prepare`/`accept` 请求，首先记录当前回复，然后统计收到的总回复数，如果已经超过半数 Acceptor 接受，则转到下一个阶段
- 如果接受的不是当前 `prepare`/`accept` 请求，则忽略

### `accept` 选值规则
在 `accept` 请求中需要携带当前 proposer 的提议值，这个值的选择规则如下
- 如果所有回复的 Acceptor 都未接受过值(也就是 `accepted` 为空），则使用当前 Proposer 自己的值
- 否则, 找出 Acceptor 中 `accepted` 对应序号最大的值，继承其 `value` 作为提议值

> [!NOTE]
> 后续文章中 `(#a, (#b, X))` 表示 Acceptor 中 promised 的序号为 `a`, 接受了序号 `b` 提议的 `X` 这个值，`(#a, -)` 中的 `-` 表示仅有 promised 还没有接受的值

为啥需要继承所有 Acceptor 中接受的值中序号最大的值呢？我们以 N = 3 为例，假设 Proposer(P1) `prepare` 的请求收到了 A2 的回复 `(#4, (#3, X))`, A3 的回复 `(#3, -)`，在这种情况下，我们需要找到一个安全的值进行提议。当前系统有如下几种情况

|   | A1 | A2 | A3|
| -- | -- | -- | -- |
| 1 | (#5, -) | (#4, (#3, X)) | (#3, -) |
| 2 | (#4, (#3, X)) | (#4, (#3, X)) | (#3, -) |
| 3 | (#?, (#?, Y)) | (#4, (#3, X)) | (#3, -) |

> 假设 `P1` 自己的提议值记为 `Z`

- 对于第一种情况，我们可以提议 `X` 或者 `Z`（假设 `P1` 自己的值是 `Z`)，不管是 `X` 还是 `Z` 都有可能最终成为 chosen，在当前情况下提议 `X` 或者 `Z` 都是安全的
- 对于第二种情况，整个系统已经有 chosen `X` 我们提议 `X` 是安全的，因为不会影响 `chosen` 的值，如果我们提议 `Z` ，当 A2 和 A3 都接受之后，`Z` 会成为新的 `chosen` 这将影响 Paxos 的 safety 原则，因此该情况下只能提议 `X`
- 对于第三种情况，会稍微复杂一点
  - 如果 `?` < 3 那么 A2 和 A3 会拒绝当前的提议值 `Y` 将变回第一种情况
  - 如果 `?` = 3 这种情况不可能发生，可以先思考下为什么，文末有参考
  - 如果 `?` = 4 同样不可能发生
  - 如果 `?` > 4，同样不可能发生，这个和 `?` 不可能等于 3 或者 4 是否一样，为什么，文末有参考

因此在所有的情况中提议 `X` 是一个安全的值，所以 Paxos 中会选择「继承已有最大编号的值」这一个规则。

## 实现

学习者需要实现 proposer 中的核心逻辑，并通过所有测试

1. 执行 `cargo x copy-test --chapter 2` 将 ch2 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中 ch2 相关的注释解开
3. 实现 `paxos-learner-core/propoer.rs` 中的 TODO
4. 执行 `cargo test -p paoxs-learner-supplied-tests chapter_2` 进行测试，确保所有测试通过后进入下一节

## 附

1. 为什么 `?` 不可能等于 3

<details class="answer">
<summary>点击查看答案</summary>
因为 A2 处接受到的是 `(#3, X)` 也就是 `#3` 提议的值是 `X`，同时在整个系统中我们要求序号是严格递增的，如果 `?` 等于 3 则提议值一定是 `X`，现在提议值不是 `X` 则 `?` 一定不是 3
</details>

2. 为什么 `?` 不可能大于 4

<details class="answer">
<summary>点击查看答案</summary>
如果 A1 中的 `?` 大于 4 表示对应 Proposer 在 prepare 拿到了至少 2 个节点的同意回复，除了 A1 外还有一个，那么该节点的 `promised` 一定大于 4，当前 A2 和 A3 的 `promised` 值最大的是 4，因此不可能。
</details>

3. 为啥 `accept` 阶段需要从 Acceptor 中选择序号最大的值作为当前提议值，能否选择最小的，能否一直选择自己的值，为什么？

> [!TIP]
> 从 safety 和 liveness 两方面进行考虑

<details class="answer">
<summary>点击查看答案</summary>
- 如果选择最小的，
- 如果一直选择自己的
</details>


- 这里是否需要增加 prepare/accepting 状态超时的情况呢？
  - 超时会影响的是啥（单点，还是单轮）

