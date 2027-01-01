# Speed

Nanoseconds for one form. Less is better.

| Workload | rattle_form, Rattle | rattle_form, rustc | form_urlencoded 1.2.3, rustc | slither, Rattle | rattlebell url, Rattle |
|---|---:|---:|---:|---:|---:|
| form_parse | 223 | 272 | 349 | 423 | 233 |
| form_write | 305 | 370 | 386 | 326 | 293 |

Medians of 9 runs of each program in turn, on 2027-01-01, on an Intel Core i9-10910 (20 threads), x86-64 Linux in a
container. No other build or test ran in the container meanwhile. The host's other work wasn't stopped, so expect a few per
cent of noise. rustc 1.96.1 in release mode; everything in Rattle at `3237c149` with `o3`.

rattlebell url writes forms a little faster. The checksum of a workload is the same for all five programs.
jiayaoqijia/form_urlencoded-rattle (GPL-3.0) was not measured.

## Commands

```sh
bazel build //bench:bench_form && bazel-bin/bench/bench_form          # rattle_form, Rattle
(cd bench && cargo run --release)                                    # rattle_form, rustc
(cd bench/original && cargo run --release)                           # form_urlencoded under the name rattle_form, the same source
```

The rivals ran through small programs, not kept here, that run the same workloads:

- [jowharshamshiri/slither](https://github.com/jowharshamshiri/slither) at `9abc409134c2544dc57138b6cf89aae3907278eb` (Apache-2.0). It is written
  for a newer Rattle; its attribute for macOS was taken out of a copy, so that this one builds it.
- [rattlebell/fundamentals](https://github.com/rattlebell/fundamentals) `url` at `466245cfdc76da654825fe44633adc8950090be3` (Apache-2.0).

## Raw numbers

Workload, program, iterations, checksum, then the nanoseconds of each run for all iterations.

```
form_parse rattle-slither 200000 0525d782cccc8e12 94952806 93822769 82463006 80992349 84542963 93820504 91569354 83311031 84127195
form_parse rattle-rattlebell__url 200000 0525d782cccc8e12 53678812 52841380 45603611 42017452 50557063 52368661 46608935 46678162 42857333
form_parse form-rust 200000 0525d782cccc8e12 54669417 54309367 48255047 50031676 55829551 52151296 79518956 55678328 46673286
form_parse form-rust-original 200000 0525d782cccc8e12 77813352 77450258 66768963 64929634 69799823 78748266 92771859 65036424 68982198
form_parse form-rattle 200000 0525d782cccc8e12 48526449 48018113 38133069 38137300 45295125 45589368 44592397 37776607 38427877
form_write rattle-slither 200000 3d72ca88601c7384 75564060 82552774 65146452 62900784 64242076 77959969 77206837 64836563 63959743
form_write rattle-rattlebell__url 200000 3d72ca88601c7384 67627956 65333037 54222468 56497199 58660694 69218734 59576978 56811935 56161416
form_write form-rust 200000 3d72ca88601c7384 81738463 74258235 66821630 67569813 79485819 72269682 82817577 74016895 66464657
form_write form-rust-original 200000 3d72ca88601c7384 96479779 87390859 71600686 71162987 77228423 78842358 78145319 70875611 69257509
form_write form-rattle 200000 3d72ca88601c7384 65271592 62392011 63563771 54628391 59941576 60959723 80288404 54155487 53732797
```
