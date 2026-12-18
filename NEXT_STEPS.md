# Handy Casual: what's done and what's next

Branch: `casual-style` on github.com/8s9nfnv265-debug/Handy

## What this version does

- **Casual style** in Discord and Telegram, plus any app you add under **Settings → Style**.
  - Lowercase, commas are the only punctuation, no apostrophes.
  - Swaps: you → u, let me know → lmk ("I'm" → im and "don't" → dont happen because apostrophes are dropped).
  - Links, emails, times (5:30), decimals (3.5), $ amounts and percentages are left as they are.
  - It never adds, drops or reorders words.
- **Formal style** everywhere else, polished by Apple Intelligence on your Mac: better punctuation and capitals, and no "um" or "uh".
  - A check makes sure no words were added, changed or reordered. If they were, or the polish takes over 5 seconds, the plain transcript is pasted instead.
  - You can switch it off under Settings → Style → Polish Formal Dictation.
- **Control+Option+C** switches between **Auto** (casual only in your app list) and **Casual everywhere**. It stays set until you press it again, and you can change the keys under Settings → Style.
- **Always-visible pill** at the bottom of the screen with a mic icon. It's grey for formal and pink for casual. While you speak it grows and shows live sound waves. In Auto mode its colour updates when you switch apps.
- **History is off:** no transcripts or recordings are saved.
- **Updater is off**, so an official Handy update can't replace this version.
- **Separate app ID** (`com.pais.handy.casual`), so it doesn't share settings or permissions with official Handy.

## What you do (no Terminal needed)

0. **Turn on Apple Intelligence:** System Settings → Apple Intelligence & Siri. Formal polish needs it; casual mode doesn't.
1. **Download the app.** Builds start by themselves whenever Claude pushes to the `casual-style` branch.
   - Open github.com/8s9nfnv265-debug/Handy → **Actions** and open the newest **Casual Mac Build** run.
   - When the **mac-on-intel** job has a green tick, download `handy-casual-intel-built-aarch64-apple-darwin` under **Artifacts**. It's the normal Apple Silicon app, built on one of GitHub's Intel machines.
   - Ignore the **mac** job if it says it couldn't get a machine. GitHub's Apple Silicon machines have been unavailable.
2. **Install it.** Unzip the download, open the `.dmg`, and drag Handy to Applications. If you already have official Handy installed, quit it first.
3. **Open it the first time.** The app is unsigned, so macOS blocks it.
   - Try to open it once and close the warning.
   - Go to System Settings → Privacy & Security, scroll down, and click **Open Anyway**.
4. **Grant permissions** when asked: Microphone and Accessibility.
5. **Finish setup.** Handy's onboarding downloads a speech model.
6. **Run the checklist below** and tell Claude what's off.

After each new version, you may need to remove Handy from System Settings → Privacy & Security → Accessibility and add it again, because the app is unsigned.

## Test checklist

| #   | Test                                                                | Expected result                              |
| --- | ------------------------------------------------------------------- | -------------------------------------------- |
| 1   | Look at the bottom of the screen                                    | Small grey pill with a mic                   |
| 2   | Click into Discord                                                  | Pill turns pink within about half a second   |
| 3   | In Discord, dictate "Do you have access to my GitHub? Let me know." | `do u have access to my github lmk`          |
| 4   | In Telegram, dictate "Wait, I'm on Mac, don't worry."               | `wait, im on mac, dont worry`                |
| 5   | In Notes, dictate the same sentence                                 | Normal formal text                           |
| 6   | Press Control+Option+C, then dictate in Notes                       | Pill is pink and the text is casual          |
| 7   | Press Control+Option+C again                                        | Back to Auto: Notes formal, Discord casual   |
| 8   | Dictate "Go to github.com at 5:30" in Discord                       | `go to github.com at 5:30`                   |
| 9   | Start talking in Discord, then switch to Notes before you stop      | Still casual (style is fixed when you start) |
| 10  | Settings → Style → Add App, pick Safari, dictate in Safari          | Casual                                       |
| 11  | Open the History page                                               | Empty                                        |
| 12  | While recording                                                     | Pill shows the mic and moving waves          |
| 13  | In Notes, dictate "um so I I think we should go tomorrow"           | `So I think we should go tomorrow.`          |
| 14  | In Notes, dictate "what do you think about this"                    | Your question, tidied, not an answer to it   |

## What Claude does next

1. **If the GitHub build fails:** read the build log and fix it. The Mac-only parts (app detection and the pill) couldn't be compiled in Claude's Linux workspace, so the first Mac build is their first real check.
2. **Fix anything from your checklist.**
3. **Tune the formal polish** if it drops or keeps words it shouldn't.
4. **More swaps (later):** add more from your ChatGPT export, or from a list you give.
5. **Comma tuning (later):** if there are more commas than you'd type yourself, thin them out.
6. **Smaller things:**
   - Files you drag into Handy for transcription still save to history. Turn that off too if you want.
   - The pill shows on the screen where you last dictated. If it should follow your mouse across monitors, say so.

## Where the code lives

- `src-tauri/src/casual_style.rs`: rules, mode, app detection and tests
- `src-tauri/src/actions.rs`: applies the style before pasting, toggle action, history off
- `src-tauri/src/overlay.rs`: keeps the pill on screen and lets clicks pass through it
- `src/overlay/RecordingOverlay.tsx` and `.css`: pill design
- `src/components/settings/style/StyleSettings.tsx`: Style page
- `.github/workflows/build-test.yml`: builds only the Apple Silicon Mac app, unsigned
