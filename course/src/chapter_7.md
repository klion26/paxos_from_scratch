# Online Problem Debug

本节将构建一个虚构的场景，学习者需要针对该场景回答一些相关问题，用于检验对 Paxos 的了解。

## 现象

一个 3 节点的配置服务，用 Basic Paxos 决定"哪台是主库"。每个节点同时担任 Acceptor、Proposer 和 Learner。某天同时出了两件事。
- A：客户端 C1 读到的主库是 db-a，客户端 C2 读到的是 db-b，两边都往"自己的主库"里写数据。
- B：客户端 C3 等了 30 秒，一直没拿到结果，最后超时报错。

查看到的部分日志如下所示
```  
  10:00:01  A1  accept   (3,1)=db-a                        → Accepted
  10:00:01  A2  accept   (3,1)=db-a                        → Accepted
  10:00:02  L1  learned  db-a   (收到 A1、A2 的 Accepted(3,1))   → 回复 C1
  10:02:00  A3  NTP 校时，时钟回拨 4 秒
  10:03:10  网络监控：A1↔A3 丢包率 5%，持续 3 分钟
  10:05:00  运维工单 #812："A2 磁盘 SMART 告警，已换盘，数据目录重新初始化后重新加入集群"
  10:06:00  P2  prepare  (4,2)   ← A2: Promise(无)   ← A3: Promise(无)
  10:06:00  P2  accept   (4,2)=db-b   A2、A3 → Accepted
  10:06:01  L2  learned  db-b                               → 回复 C2
  10:20:00  P1  prepare  (5,1)   ← A1: Promise((3,1),db-a)  ← A3: Promise((4,2),db-b)
  10:20:00  P1  accept   (5,1)=db-b   A1、A3 → Accepted
  10:20:00  L3  收到 A1 的 Accepted(5,1)；A3 的那条没有到达
  10:20:30  C3  超时
``` 

## 问题
 
1. 事件 A 的根因。日志里有 4 个可疑点：时钟回拨、丢包、换盘、P2 发起提案。哪个是真正的根因？其余 3 个为什么不是？并说明每个的原因。
2. 10:20 那一轮：P1 为什么提议了 db-b，而不是 db-a？这一步 P1 有没有违反「诚实」规则？
3. 事件 B：在 10:20 这一轮里，db-b 有没有被 chosen？C3 为什么没拿到结果？在不改动 Acceptor 和 Proposer 规则的前提下，L3 该怎么补救？
