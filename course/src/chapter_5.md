# Learner

整个集群在产生了 `chosen` 之后，其他的节点如何知晓这件事情呢？这就是 learner 所负责的事情。

## 流程

Learner 维护一个局部变量，记录着每个 acceptor 的 accepted，然后按照 `((round, id), value)` 去重，如果某个 `value` 收集到的票数超过半数，则表示当前已经产生 `chosen`，直接记录即可。

上述流程可以让 acceptor 在每次回复 `accept` 的时候同时发消息给 `learner`。对于理想情况，这一步之后所有的 learner 就能看到 `chosen`，但是现实往往没有那么完美，可能会出现丢包等情况。那么 learner 该如何保证在任何时候都能「学习」到 `chosen` 呢？

Learner 可以首先请求 acceptor 当前的状态，如果还不行，则可以让任意 proposer 以一个给定的 value（可以是已经接受到到 value）重新走整个流程。

下面将描述为啥重走整个流程可以，在 proposer 重走整个流程时将遇到

1. 现在整个集群还没有 `chosen`
2. 现在整个集群已经有 `chosen`

对于第一种情况来说，proposer 重新走一遍整体流程，那么最终的流程将回到正常的流程。
对于第二种情况，任何一个 proposer 在 `prepare` 阶段一定会看到 `chosen` 而且会以 `chosen` 为值进行提议（忽略 learner 指定的值），最终重新同步到 learner 的结果还是 `chosen` 这个不违反 safety 和 liveness。

## 实现

1. 执行 `cargo x copy-test --chapter 5` 将 ch5 的测试拷贝到指定目录
2. 在 `paxos-learner-core/lib.rs`, `paxos-learner-core/sim.rs` 以及 `paxos-learner-supplied-tests/lib.rs` 中 ch5 相关的注释解开
3. 实现 `paxos-learner-core/learner.rs` 中的 TODO
4. 执行 `cargo test -p paoxs-learner-supplied-tests chapter_5` 进行测试，确保所有测试通过后进入下一节
