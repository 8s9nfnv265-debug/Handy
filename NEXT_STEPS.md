# Handy Casual: what's done and what's next

Branch: `casual-style` on github.com/8s9nfnv265-debug/Handy

## What this version does

- **Casual style** in Discord and Telegram, plus any app you add under **Settings → Style**.
  - Lowercase, commas are the only punctuation, no apostrophes.
  - Swaps: you → u, let me know → lmk ("I'm" → im and "don't" → dont happen because apostrophes are dropped).
  - Links, emails, times (5:30), decimals (3.5), $ amounts and percentages are left as they are.
  - It never adds, drops or reorders words.
- **Formal style** everywhere else: Handy's normal transcript.
- **Control+Option+C** switches between **Auto** (casual only in your app list) and **Casual everywhere**. It stays set until you press it again, and you can change the keys under Settings → Style.
- **Always-visible pill** at the bottom of the screen with a mic icon. It's grey for formal and pink for casual. While you speak it grows and shows live sound waves. In Auto mode its colour updates when you switch apps.
- **History is off:** no transcripts or recordings are saved.
- **Updater is off**, so an official Handy update can't replace this version.
- **Separate app ID** (`com.pais.handy.casual`), so it doesn't share settings or permissions with official Handy.

## What you do (no Terminal needed)

0. **Start the build (one time, about 1 minute of clicks).** GitHub turns off automatic builds on forks, and only you can turn them on.
   - Open github.com/8s9nfnv265-debug/Handy and click the **Actions** tab.
   - Click the green **I understand my workflows, go ahead and enable them** button.
   - In the left list, click **Build Test**, then **Run workflow** on the right.
   - Set the branch to **casual-style** and click the green **Run workflow** button.
   - The build takes about 20–40 minutes.
1. **Download the app.**
   - Open github.com/8s9nfnv265-debug/Handy → **Actions** → **Build Test**, and open the newest run.
   - When it's green, download `handy-casual-aarch64-apple-darwin` under **Artifacts**.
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

## What Claude does next

1. **If the GitHub build fails:** read the build log and fix it. The Mac-only parts (app detection and the pill) couldn't be compiled in Claude's Linux workspace, so the first Mac build is their first real check.
2. **Fix anything from your checklist.**
3. **Formal polish (later):** once you share your macOS version, add AI cleanup to formal mode. That's Apple Intelligence on macOS 26+, or Groq with a free API key. It will include a check that no words were changed.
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
