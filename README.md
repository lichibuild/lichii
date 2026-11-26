# lichii

Community Switch & Switch 2 runtime (`zortos293/Lichii` line) pairing an integrated Mod Store with batched ASTC memory caps and Optical Flow interpolation.

<img width="651" height="471" alt="images1" src="https://github.com/user-attachments/assets/ba5c1328-b86b-4015-afa6-edcf7224ff0a" />
<img width="1294" height="816" alt="images2" src="https://github.com/user-attachments/assets/fd7a7422-3ac5-4b25-a4f2-5330d5f0fcb8" />

## Latest Milestone Highlights

- [x] **Desktop Mod Store**: Browse, verify, and install GitHub patches/cheats under `Tools` or a game's `Add-Ons` tab.
- [x] **Native HOME Menu Boot**: Launch Switch 2 dumps directly without pre-installation and toggle `Precompile All Shaders` upfront.
- [x] **Batched ASTC Recompression**: Keeps *Ocarina of Time* texture arrays inside VRAM bounds instead of spilling into system RAM.
- [x] **Optical Flow & Optional Render Thread**: Sharper pan interpolation plus an opt-in Fritchii Render Thread switch in `Graphics -> Advanced`.

<img width="480" height="360" alt="images3" src="https://github.com/user-attachments/assets/b8067ab4-c0a6-4173-9f07-73263a1809cd" />

## Title Verification Checklist

- [x] *The Legend of Zelda: Ocarina of Time (Remake)* — wall/floor texture sampling & interleaved GPU hang resolved
- [x] *Pokémon Pokopia 2.0.1* — fixed NUP boot failure when executable resides in update package
- [x] *Ori and the Will of the Wisps* — resolved Spirit Trial ghost file-lock crash
- [x] *Final Fantasy Resonance* — removed AMD horizontal dark sprite bands (24-bit depth fallback)
- [x] *Hyrule Warriors: Age of Imprisonment* — restored terrain gloom shader effects
- [x] *Super Mario Bros. Wonder (Switch 2 Edition)* — integrated 60 FPS compatibility patch

<img width="596" height="335" alt="images4" src="https://github.com/user-attachments/assets/6f5838ed-4fb2-4b6d-9176-c71a5a1b6c70" />

## Workspace Utilities

`src/astc.rs` and `src/modstore.rs` provide Rust helpers for batch sizing and SHA-256 manifest verification (`manifests/default_feed.json`).

<img width="596" height="335" alt="images5" src="https://github.com/user-attachments/assets/3ba4acf4-57e3-4576-9982-8c8a79517e88" />
