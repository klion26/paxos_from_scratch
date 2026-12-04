# Persist
在分布式生产环境中，随时都可能会有节点故障，应对故障也是 Paxos 范围内的事情，本节我们将讲述如何应对和处理故障，不同节点需要保存哪些信息，以及为什么

## 流程

从前面可以系统有 Proposer 和 Acceptor 两类节点，其中 Proposer 包含如下信息

- `id`
- `max_round_seen`
- `my_value` - 自己的提议值
- `chosen`

Acceptor 包含如下信息
- `promised`
- `accepted`

最稳妥的情况肯定是所有信息都落盘，但落盘是有成本的，因此我们希望尽可能少的进行，也就是只对必要的信息进行落盘。Paxos 中最少情况下只需要将 Acceptor 的信息落盘即可（可以思考下为什么，然后和文末参考答案对照）。

Acceptor 本地的信息只有在处理 proposer 的请求后才可能发生变化，因此落盘会有两个不同的时机:
- 在 acceptor 回复 proposer 之前进行落盘
- 在 acceptor 回复 propser 之后进行落盘

其中第一种会遇到回复消息已经发送出去，然后自己 crash 的情况，在这种情况下，重启后 acceptor 看不到已经发送的消息，会导致整个系统的状态不一致，因此不行; 第二种则不会有这种情况，能保证 acceptor 在恢复后与 crash 前的状态是一致的。

## 实现

1. 执行 `cargo x copy-test --chapter 4` 将 ch4 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs`, `paxos-learner-core/sim.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中 ch4 相关的注释解开
3. 实现 `paxos-learner-core/sim.rs` 中 ch4 的 TODO
4. 执行 `cargo test -p paoxs-learner-supplied-tests chapter_4` 进行测试，确保所有测试通过后进入下一节


## 附录

1. 为什么可以不保存 proposer 的信息，是否需要满足什么条件？

<details class="answer">
<summary>点击查看答案</summary>

因为 proposer 可以使用全新的信息重新发起一次即可

虽然 proposer 可以不保存信息，但是为了应对 crash 重启的情况，需要在 crash 之后使用不同的 id，不然 id 相同，round 重置，则可能导致 crash 后 (round, id) 提议不同的值，产生两个 chosen。该情况可以使用如下两种方式实现

- id 使用 UUID 或者 `base_id + crash_id` 组成
- id 不变，但是持久化 `max_seen_round`，每次从 `max_seen_round` 恢复继续往下走

</details>

2. 如果 proposer/acceptor 的磁盘坏了，那么这个节点是否还能够加回到集群，为什么
3. 如果觉得单条消息需要写盘太慢，是否可以攒批写盘，可以的话有啥要求，不可以的话为什么？

<details class="answer">
<summary>点击查看参考答案</summary>

可以使用攒批写盘，但是需要保证该批次的所有消息需要落盘之后才回复
</details>
