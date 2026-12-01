# Game diagnostics: historical run notes

Use [native-run](../native-run.md) and [tools](../tools.md) for current launch, F9, validation and profiling procedures. The [original donor run notes](https://github.com/0FL01/Boxon/blob/fbf8a5e5/docs/learnings/running-the-game.md) explain the older log/capture references in source. Do not use blanket wineserver kills, donor scratch wrappers or a full world replay as the default probe.

The donor's world RenderDoc capture replay exceeded practical RAM; prefer a targeted pixel/one-frame diagnostic or standalone component. Native Phoenix RGP also hit a separate SQTT buffer overflow, not a successful hardware stall capture. See the [profiling direction](../ROADMAP.md#gpu-hardware-attribution).
