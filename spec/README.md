# Formal spec in TLA+ for Tezcore
Model-checking the core reliability part of the Tezcore protocol design. Core reliability here means delivering data from sender to receiver in-order, without gaps or duplicates despite network faults such as packet loss, duplication, and reordering. Check `Tezcore.tla` for more details about the spec and how it works.

## Running locally (via command line)
As a prerequisite, make sure you have [Java](https://www.java.com/en/download/help/download_options.html) and [TLA+](https://github.com/tlaplus/tlaplus#use) installed.
```sh
git clone https://github.com/priller-dev/tezcore.git
cd tezcore/spec/
java -cp <PATH_TO_YOUR_tla2tools.jar> tlc2.TLC Tezcore
```

Successful output looks like this:
```
Starting... (2026-11-28 13:11:27)
Implied-temporal checking--satisfiability problem has 1 branches.
Computing initial states...
Finished computing initial states: 1 distinct state generated at 2026-11-28 13:11:27.
Progress(16) at 2026-11-28 13:11:28: 101,487 states generated, 6,531 distinct states found, 0 states left on queue.
Checking temporal properties for the complete state space with 6531 total distinct states at (2026-11-28 13:11:28)
Finished checking temporal properties in 10s at 2026-11-28 13:11:39
Model checking completed. No error has been found.
  Estimates of the probability that TLC did not check all reachable states
  because two distinct states had the same fingerprint:
  calculated (optimistic):  val = 3.4E-11
101487 states generated, 6531 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 16.
The average outdegree of the complete state graph is 1 (minimum is 0, the maximum 7 and the 95th percentile is 6).
```
