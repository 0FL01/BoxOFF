# CPU lookup probe (2026-11-30)

Run from repository root with `rustc --edition=2021 -O tools/research/umem-lookup-probe.rs -o /tmp/umem-lookup-probe`; then run that executable. Uses unmodified donor `lookup.rs` and `lockwait.rs`, with an additional stable 64 KiB flat-index candidate (8 MiB directory plus records, mixed 4/16 KiB units fall back to radix). One CPU process; no perf hardware counters available. Queries are synthetic clustered or scattered across 16,384 units with holes and alias identities, 2M exact comparisons per configuration. Timing is ns/query; four alternating pairs per configuration. This is not a real game histogram, a concurrent implementation, or a runtime patch. Additional memory, invalidation/epoch publication, gap queries and mixed-unit lifetime must be considered. 

```text
setup mixed=false records=14043 index_bytes=8388608 record_bytes=1441792 setup_ms=6.921
mixed=false scattered=false trial=0 radix_ns=16.171 flat_ns=5.527 checksum=7539752736456232501
mixed=false scattered=false trial=1 radix_ns=16.474 flat_ns=6.011 checksum=7539752736456232501
mixed=false scattered=false trial=2 radix_ns=16.427 flat_ns=6.307 checksum=7539752736456232501
mixed=false scattered=false trial=3 radix_ns=17.570 flat_ns=6.645 checksum=7539752736456232501
mixed=false scattered=true trial=0 radix_ns=70.731 flat_ns=12.036 checksum=7535786090377391854
mixed=false scattered=true trial=1 radix_ns=36.964 flat_ns=11.256 checksum=7535786090377391854
mixed=false scattered=true trial=2 radix_ns=36.060 flat_ns=11.507 checksum=7535786090377391854
mixed=false scattered=true trial=3 radix_ns=58.888 flat_ns=10.307 checksum=7535786090377391854
setup mixed=true records=16851 index_bytes=8388608 record_bytes=1441792 setup_ms=3.373
mixed=true scattered=false trial=0 radix_ns=15.105 flat_ns=7.851 checksum=6503634953356468456
mixed=true scattered=false trial=1 radix_ns=15.305 flat_ns=7.710 checksum=6503634953356468456
mixed=true scattered=false trial=2 radix_ns=14.730 flat_ns=7.866 checksum=6503634953356468456
mixed=true scattered=false trial=3 radix_ns=16.123 flat_ns=8.421 checksum=6503634953356468456
mixed=true scattered=true trial=0 radix_ns=34.417 flat_ns=14.351 checksum=6500848951694194041
mixed=true scattered=true trial=1 radix_ns=34.199 flat_ns=14.118 checksum=6500848951694194041
mixed=true scattered=true trial=2 radix_ns=29.954 flat_ns=13.798 checksum=6500848951694194041
mixed=true scattered=true trial=3 radix_ns=36.289 flat_ns=13.789 checksum=6500848951694194041
```

Process rusage: wall 1.655 s, user 1.605 s, system 0.044 s, max RSS 31,040 KiB. The original radix remains unchanged.
