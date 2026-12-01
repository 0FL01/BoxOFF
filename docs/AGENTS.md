# Engineering notes

Root [AGENTS.md](../AGENTS.md) sets Boxon's target and boundaries. The [inherited VKtory rules](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/AGENTS.md) explain the original incidents; donor hardware targets and exact-parity release policy are not Boxon requirements.

- Keep one native backend. Follow an affected operation from PE ingestion through the tape, submission and completion. For guest semantics, consult the old path/donor and the ISA or API contract; document why any deviation is correct. Deliberate approximations must replace defined outputs and be named as such.
- Buffers, images and descriptor slots need explicit ownership and invalidation. An unchanged logical key is not proof of unchanged binding/content. In-flight aliases retain their backing until all relevant queues and host users retire. No manufactured completion or silent drop.
- New `vkCmd*` recording in vkback goes through `tape.rs`. Keep hot paths free of blocking diagnostic writes. Use the existing writer/trace and catalogue a useful new tool in [tools.md](tools.md).
- Keep native file-size and switch policy checks passing. Every new switch needs an owner and a removal condition. Remove retired branches, registry entries and cache-key inputs together. Do not retain obsolete implementations merely for A/B.
- Frame time, thread on-CPU time, queue spans, descriptor counts and physical residency answer different questions. Compare the same scene, inputs and cache protocol; repeat when variability can explain a result. Verify changes that affect rendering with actual game-only images. Do not publish those images or raw title data.
- Prefer targeted tests plus the closest runtime check. Vulkan diagnostics must be comparison-scoped: existing validation debt is not a pass. Reuse the [launch and test procedure](native-run.md), not old donor or D3D12 commands.
