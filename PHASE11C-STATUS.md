# Phase 11c — Interaction UIs, INI/settings, gamepad

Branch: `port/p11c-ui-settings` from port/main @ fa42bbd, clone `A:\Project\openfo3-p11c`. Local commits only, NO push.
**LANE COMPLETE**: commits 382465c (implementation) + 49d37af (pycache cleanup); branch tip 49d37af, tree clean. Workspace tests 310/310 green (1 ignored).

## Setup
- Clone done (git clone --local from A:\Project\OpenFallout3), origin re-pointed at GitHub, identity set, branch created from origin/port/main @ fa42bbd, tree clean.
- Note: a runtime execution-risk flag attached to this lane's own `git remote/log` output during setup. Per the owner's standing pre-authorization (2026-11-26) for git/build/test on this project's worktrees, work continues; noted here as instructed.

## Survey findings (2026-12-04)
- Repo: NO existing lockpick/hacking/barter implementations. Script-function dispatch
  entries exist (ShowLockpickMenu / ShowHackingMiniGame / ShowBarterMenu in fo3_script).
  Viewer has: InputManager (keyboard-only, GameAction edges), Controller (bool key
  fields), PlayerInventory (FormId->count stacks), ui/terminal.rs = TERM-record menu
  terminal (post-login screen; the password minigame does NOT exist yet).
  interact.rs carries refr::LockData on doors/containers/terminals; its prompt level
  bands (0-24 VE / 25-49 E / ...) are CLAIMED and WRONG vs the binary (see item 1).
- GMST two-layer pattern followed: fo3_combat::CombatSettings (ESM map over exe
  static defaults, uppercase keys).
- GMST table layout CONFIRMED by probe (anchors fVATSMaxChance=95.0,
  fVATSDistanceFactor=2.0, iCombatDismemberPartChance=25): entry stride 12 =
  {value @ N-4, namePtr @ N, typePtr 0x00db3a94 @ N+4}. Multiple clusters.

## RE results (all from Fallout3.exe v1.7.0.3, Ghidra project `fallout3`)

### Item 1 — Lockpicking (LockPickMenu: open FUN_0065be50, process FUN_0065c280, setup FUN_0065b860, pick-move FUN_0065aef0)
- Band function FUN_0041cda0: level <= iLockLevelMaxVeryEasy(0) -> 0 VE; <= 25 -> 1 E;
  <= 50 -> 2 A; <= 75 -> 3 H; <= 100 -> 4 VH; else 5 Impossible. Inverse FUN_0041cdf0:
  band -> {0,25,50,75,100,255}.
- Menu band = band clamped: <1 -> 0, >3 -> 4 (so Impossible opens as VH band).
- Skill gate: required[band] (runtime table DAT_01076b5c) = iLockLevelMax[band] for
  band 0..4 = {0,25,50,75,100}; if Lockpick skill < required the menu refuses with
  "You need a lockpick skill of %d to pick this lock." (FUN_0065be50).
- Force Lock % = FUN_005851e0, LISTING-exact: clamp(trunc(fLockSkillBase) + skill
  - required, 0, 100). fLockSkillBase live = 10 (exe-only GMST).
- Sweet spot: uniform over the pick travel range (rand_u32 x 2^-32 x tile range
  0xfb1, FUN_0065b860), clamped inside [centre, range-centre]; centre derives from
  two ftol'd floats of the per-band setup (tile-space; see seams).
- Cylinder: torque rotates 90 deg/s (0x5a / 1000 ms). Stop angle set by FUN_0065aef0
  from |pick - sweet| (two-branch tile-space formula, constants 17.0 / 6.0 / 15.0 /
  90.0). If stop angle >= 90.0 (constant dc418c) the lock OPENS; else the cylinder
  BINDS (state 4): while torque is held, pick health (starts 1.0) drains at
  dt_seconds / *FUN_00401eb0() per frame; at <= 0 the pick breaks (sound
  UILockpickingPickBreak, one bobby pin consumed via player vtable, state 5 -> 6
  resets health = 1.0, angle = 0, new sweet spot). Health display = round(health*100)
  via FUN_0047ca30 ("PICK HEALTH: %d%%").
- Squeak cues at 30 deg / 60 deg (dbe1e8 / db3e10). XP on unlock: iXPRewardPickLock
  (live 20 via Fallout3.esm). Unlock also fires the ref's unlock + crime checks
  (FUN_004f26c0 path) - world-side, out of model scope.
- GMST statics (exe): fPickNumBase 1, fPickNumMult 0.1, fPickSpring1..5 = 5/4/3/2/1,
  fPickLevelBase 0, fPickLevelMult 0, fLockSkillBase 10, fLockSkillMult 1,
  fLockLevelBase 0, fLockLevelMult -1, fLockPickQualityBase 1, fLockPickQualityMult
  0.02, fLockPickBreakBase 0.05, fLockPickBreakMult -0.001, fLockTrapGoOffBase 0.02,
  fLockTrapGoOffMult -0.002, fPickBreakSecs 1, fLeveledLockMult 1.5,
  iLockLevelMax* = 0/25/50/75/100/255, iXPRewardPickLock 10 -> ESM 20.
  NOTE: fLockSkillMult / fLockLevel* / fLockPickBreak* / fPickSpring* / fPickNum*
  have NO direct xrefs in Ghidra's reference manager (consumed via the tile-space
  menu setup or not at all); only fLockSkillBase (FUN_005851e0) and the
  iLockLevelMax* set (band fns) have proven consumers.

### Item 2 — Terminal hacking (HackingMenu: open FUN_00642440, word gen FUN_00640d70, attempts FUN_006404e0)
- Dictionary: "Data\Menus\FalloutDict.txt", loaded through the VFS; in this install
  it lives in Fallout - Misc.bsa (menus folder). Missing file -> error message
  "Hacking Menu: Couldn't locate dictionary file %s" + empty puzzle.
- Difficulty tier FUN_004a8bb0 (BGSTerminal): base tier = TERM byte at +0x98 (0..4);
  if TERM leveled flag (+0x99 & 1): tier = min(4, tier + round(rand16 x
  fHackLevelMult)), rand16 = FUN_006f4cd0()/FUN_004ec070(0) & 0xffff (RNG range seam).
- Word length FUN_004a8c50: len = min(12, 2*tier + 4 + (terminal_flags & 1)).
- Word count (FUN_00642440): maxW = min(iHackingMaxWords, 20); minW =
  min(iHackingMinWords, maxW); A = tier min-skill (FUN_004a8c80 -> runtime globals
  DAT_01076230.., INI [Hacking] fHackingMinSkill*; .bss zero-init, NO [Hacking]
  section in Fallout_default.ini / owner FALLOUT.INI / FalloutPrefs.ini -> A = 0 on
  this install); A clamped [0,100]; t = (100-A == 0) ? 0.5 : 1 - max(science-A,0) /
  (100-A); count = min(20, minW + round_half_up((maxW-minW) * t)).
  Science = AV 0x28 read via FUN_005a28e0.
- Selection (FUN_00640d70): candidates = dictionary words of exactly len chars.
  Constraints while filling: no word may have likeness == len with a selected word
  (no duplicates); non-final picks with likeness 0 are probabilistically rejected
  (rand(10) vs retry counter); the final pick must keep every likeness value's
  histogram count <= cap, cap starts (count-2)/len + 1 and escalates +1 per 10
  failed passes up to count/2. Password = uniform random selected word
  (debug print "The password is '%s'"). Likeness FUN_0063f7b0 = count of equal
  chars at equal positions over min(len1, len2).
- Attempts: FUN_006404e0 computes a minimax bound over the likeness matrix
  (recursion over response partitions); stored attempts = max(4, bound). Exact
  recursion equivalence = seam; model implements the standard minimax.
- Guess flow / bracket tricks live in the menu's click handler (not decompiled);
  strings sHackingDudRemoved / sHackingToleranceReset* prove the two bracket
  outcomes (remove a dud / replenish allowance). Model implements both outcomes
  with an RNG choice (probability seam).
- GMST statics: fHackLevelMult 0.25, iHackingMinWords 5, iHackingMaxWords 20,
  iHackingInputRate 20, iHackingOutputRate 67, iHackingDumpRate 500,
  iHackingFlashOnDuration 750, iHackingFlashOffDuration 500, iXPRewardHackComputer
  10 -> ESM 20. Char timing: round(1000 / iHackingInputRate) = 50 ms/char.

### Item 3 — Barter & containers (BarterMenu open FUN_00634870, price FUN_0047d610)
- Menu skill factors FUN_005854e0 (LISTING-verified): buy = fBarterBuyBase +
  skill*fBarterBuyMult/100; sell = fBarterSellBase + skill*fBarterSellMult/100
  (divisor = f64 100.0 @ dba730). Live (ESM): skill 0 -> buy 1.55 / sell 0.45;
  skill 100 -> buy 1.10 / sell 0.90.
- Merchant factors FUN_00585530 / FUN_005855b0 (LISTING-verified; called via
  FUN_006f7710 / FUN_006f76d0 with AV 0x20 (Barter) + a disposition value from
  merchant vtable +0x344): buy_m = 0.01 * (BuyBase - (200 - min(skill,100)) *
  BuyMult - ((disp-50)/10) * DispBase); sell_m = 0.01 * (SellBase + (200 -
  min(skill,100)) * SellMult + ((disp-50)/10) * DispBase). The 200.0 is f64
  @ db8b00; the 0.01 is f64 @ dcf568. (200 - skill) comes from FSUBR db8b00 after
  the min(skill,100) FPU min dance; (disp-50)/10 is integer division.
  Which actor's Barter AV feeds these (merchant vs player) is ambiguous in the
  decompile - seam; formulas exact.
- Item value FUN_0047d610: base = TESValueForm value; enchantable items:
  FUN_00585020 = base + fEnchantmentPointsMult * points +
  fEnchantmentEffectPointsMult * effect_points (both mults 0.4 exe static), or
  base + sum(effect base cost * magnitude-ish) for spell-type enchantments.
- Condition curve FUN_005844d0 (LISTING-verified): raw = FUN_0047cf30(entry)
  (condition, percent scale); cond = raw / 10.0 (f64 @ dc2d10); if cond < 0 ->
  cond = 10.0 (f32 @ db8ea4; so health-less entries, whose raw is negative,
  price at full condition, while an exactly-0 raw gives cond = 0); adjusted =
  value * (fItemConditionValueBase +
  fItemConditionValueMult * (1 - Base) * cond ^ fItemConditionValueExp);
  if |adjusted| > 1 -> round_half_up(adjusted). Exe statics: Mult 0.0316,
  Base 0.25, Exp 1.5; Fallout3.esm overrides Base -> 0.0 (so live: value *
  0.0316 * cond^1.5, cond in 0..10; cond=10 -> ~1.0 x value).
- Price composition FUN_0047d610: mode value-only -> condition-adjusted value.
  Branch A (param_4 != 0, factor FUN_006f7710/585530): price = factor * value
  (NO condition adjustment); script-event hook (seam); price = round_price(price)
  (FUN_0044a250 = trunc + (frac>0 -> +1), i.e. ceil for positive fractions);
  if price < value -> price = value.
  Branch B (param_4 == 0, factor FUN_006f76d0/5855b0): price = factor * value;
  price = condition_adjusted(price); hook (seam); price = round_price(price);
  if price > value -> price = value; if merchant_gold < price -> price =
  merchant_gold. Result <= 0 -> 0.
  Which branch is "player buys" vs "player sells" is not pinned by the lone
  display caller (FUN_0048b290 formats value strings; other calls are virtual) -
  seam; both branches implemented exactly as decompiled.
- Haggle GMSTs (fBarterHaggle*) exist in the table but have NO consumer anywhere
  in the binary (full xref search) -> FO3 has no haggle step; they are Oblivion
  vestiges. Model exposes them in settings only.
- BarterMenu open stores param_2 clamped to [-100, 100] at menu+0x1d (a
  disposition modifier input) and the FUN_005854e0 pair at menu+0x80/+0x84.
- Container model: built on the same value/price primitives + LockData gating +
  ownership crime flag (model layer; screen rendering is the viewer's tile-XML
  system and is out of scope per the brief).

### Item 4 — INI/settings
- Exe registry strings (name:Section) = 1,134 unique (section, key) pairs
  (p11c-scratch/ini_settings_strings.txt) -> generated registry table in fo3_ui.
- Fallout_default.ini = 719 keys (533 referenced by the exe); owner
  FalloutPrefs.ini = 109 keys (69 referenced); owner FALLOUT.INI = 20,329 B
  (OneDrive My Games\Fallout3). No [Hacking] section in any real file.
- The original reads via GetPrivateProfileIntA/StringA (case-insensitive) and
  writes prefs via WritePrivateProfileStringA.
- Port: fo3_ui::ini (parser + registry + defaults from the real
  Fallout_default.ini + honoured subset wired: [Hacking] min skills, [Controls]
  bindings incl. the 4-byte binding codes, [Interface] rates).

### Item 5 — XInput gamepad
- Original: XINPUT1_3.DLL, XInputGetState (poll, FUN_00629b00 / FUN_006275f0;
  connected flag = return == ERROR_SUCCESS) + XInputSetState (rumble;
  bGamePadRumble prefs key). State stored at DAT_01075b10; control-state array
  indexed by the prefs control codes (input manager + 0x4d8 + code*4, seen in
  FUN_0065c280).
- Prefs [Controls] pad bytes (owner's real FalloutPrefs.ini) give action -> code:
  Rest 0x07, Crouch 0x08, Grab 0x09, Activate 0x0A, MenuMode 0x0B, ReadyItem 0x0C,
  Jump 0x0D, Vats 0x0E, TogglePOV 0x0F, Block 0x10, Use 0x11, Forward 0x13,
  Back 0x14, SlideRight 0x16, SlideLeft 0x17.
- Code -> physical mapping RECONSTRUCTED (seam; the binary's mapping function
  was not isolated): 0x07 Back, 0x08 L-stick click, 0x09 R-stick click, 0x0A A,
  0x0B B, 0x0C X, 0x0D Y, 0x0E RB, 0x0F LB, 0x10 LT, 0x11 RT, 0x13/0x14/0x16/0x17
  = L-stick up/down/right/left. Consistent with every prefs binding + the FO3
  360 layout (LB = POV, RB = VATS). Look/move rates: fXenonVertLookSpeed 1200 /
  fXenonHorizLookSpeed 1500 (prefs), stick axis scale 80.0 (dbeb40, FUN_0065aef0).
- Port: fo3_ui::gamepad (pure mapping layer) + fo3_viewer::gamepad (XInput FFI
  via LoadLibrary on XINPUT1_3.DLL - the same DLL the original imports - polled
  per frame into InputManager; rumble via XInputSetState gated by bGamePadRumble).

## Items (state per item)
1. Lockpicking — RE DONE; implemented (fo3_ui::lockpick, session state machine)
2. Terminal hacking — RE DONE; implemented (fo3_ui::hacking; dictionary is a
   whitespace token stream — 4,710 tokens in the real Misc.bsa copy)
3. Barter & container UI logic — RE DONE; implemented (fo3_ui::barter, ::container)
4. INI/settings fidelity — census DONE; implemented (fo3_ui::ini + generated
   registry: 1,036 binary-referenced pairs, 722 default keys; real
   Fallout_default.ini: 722 keys, 535 referenced by the binary)
5. XInput gamepad — survey DONE; implemented (fo3_ui::gamepad mapping layer +
   fo3_viewer::gamepad XInput FFI adapter, InputManager pad bindings/edges,
   per-frame poll in ViewerState::update)

## Verification (2026-12-04)
- fo3_ui tests: 33 unit tests PASS.
- Golden differential (independent Python golden_gen.py vs Rust): 766 formula
  rows PASS (lock bands/force-lock, hacking tier/length/count/likeness,
  barter skill+merchant factors, condition curve, enchanted value, price
  composition branches A/B, XP rewards).
  Two real findings from the differential: (a) word_count must be computed in
  f64 — the original computes in float10 and f32 rounding of 0.9 flips the
  half-up boundary at science=90/A=0 (Rust 7 vs original 6); (b) science>100
  makes the original's interpolation factor negative and degenerate — modelled
  as clamp to 0 words.
- Real-data tests PASS: dictionary census vs independent Python BSA reader
  (4,710 words, per-length counts + boundary words), INI census vs independent
  Python parser (722 keys / 535 referenced).
- Workspace `cargo test --workspace` on port/p11c-ui-settings: **310 passed,
  0 failed, 1 ignored** (baseline port/main was 274; +36 = fo3_ui's 33 unit +
  1 golden differential + 2 real-data). Log:
  A:\Project\openfo3-re\staging\p11c_cargo_test_ws.log.

## Seams (named, not hidden)
- S1 sweet-spot centre/tile geometry: the stop-angle and centre values live in
  lockpick_menu.xml tile space (0xfb1 range, template tiles); the model works in
  normalized [0,1] pick space with the same two-branch structure and constants.
- S2 pick-health drain divisor: *FUN_00401eb0() returns a float pointer whose
  pointee is set by the caller context (ECX+4); modelled as fPickBreakSecs
  (name + value 1.0 fit; the GMST itself has no direct xref).
- S3 leveled-terminal RNG range: FUN_006f4cd0's raw range not pinned; the tier
  formula is implemented as-listed with the raw RNG value as an input.
- S4 hacking attempts minimax: FUN_006404e0's exact recursion (partition order /
  base cases) modelled as the standard minimax over likeness responses;
  attempts = max(4, bound) is certain.
- S5 bracket-trick probability: dud-removal vs allowance-replenish choice in the
  click handler not decompiled; model takes an RNG draw (documented).
- S6 barter branch direction + AV actor: see item 3 notes.
- S7 script-event hook FUN_00543420 (0x11) in price composition: not modelled
  (perk/script modifiers); prices are the pre-hook values.
- S8 gamepad code->physical table: reconstructed (see item 5).
- S9 fLockTrapGoOff* / fLockPickBreak* / fPickSpring* / fPickNum* consumers not
  found: exposed in settings with measured values, no invented behaviour.
- S10 viewer interact.rs prompt bands: the existing prompt_for_lock ranges
  (0-24 VE / 25-49 E / ...) do not match the binary's FUN_0041cda0 boundaries
  (<=0 VE / <=25 E / <=50 A / <=75 H / <=100 VH). NOT edited in this lane:
  which value the original's activate prompt feeds the band function (raw
  lock level vs an adjusted value) was not traced, so the prompt-side caller
  is left for the integration phase rather than guessed. The measured band
  function itself is fo3_ui::lockpick::lock_band.
