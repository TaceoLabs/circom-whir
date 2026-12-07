# Semaphore v4, tree depth 30

Used by `examples/semaphore.rs`.

- `semaphore.circom`: copied verbatim from [semaphore-protocol/semaphore](https://github.com/semaphore-protocol/semaphore) `packages/circuits/src` at commit `cffa357aea3de26119713fdef9edf675b720c453` (`@semaphore-protocol/circuits` 4.14.5, MIT).
- `binary-merkle-root.circom`: copied verbatim from [zk-kit.circom](https://github.com/privacy-scaling-explorations/zk-kit.circom) `packages/binary-merkle-root/src` at commit `c322e17468dd601729a2c6544807c742939553ab` (`@zk-kit/binary-merkle-root.circom` 2.0.0, MIT).
- `semaphore30.circom`: `Semaphore(30)` with `message` and `scope` public.
- `semaphore30.graph` (checked in) and `semaphore30.r1cs` (git-ignored, `just semaphore-r1cs` builds it): built with Circom 2.2.2 (O2) and the circom-witness-rs v0.5.1 graph builder, against [circomlib](https://github.com/iden3/circomlib) v2.0.5:

```bash
circom semaphore30.circom -l path/to/circomlib/circuits --r1cs --O2 -o .
# in a checkout of circom-witness-rs v0.5.1
cargo run --release -p circom-witness-graph-builder -- semaphore30.circom semaphore30.graph path/to/circomlib/circuits
```
