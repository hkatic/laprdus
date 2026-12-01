# TODO

The work planned and in progress, and the questions waiting for an answer.
The bugs themselves are described in [ISSUES.md](ISSUES.md).

- A done item gets `[x]` and its commit.
- It is removed, with its entry in ISSUES.md, once it is confirmed.

## Voices by language (2026-12-01)

The maintainer's request of 2026-12-01 changes the rule "every voice speaks every language". The formant voices are named per language (zvonko: Zvonko hr, Milorad sr, Senad bs, Boštjan sl; stojan: Krešimir hr, Stojan sr, Enes bs, Matjaž sl; mirsad: Ante hr, Aleksandar sr, Mirsad bs, Jernej sl; Polish on `lang-pl`: Janusz, Franciszek, Piotr); Josip, Vlado, Detence, Baba and Đedo speak hr, sr and bs only; the singing presets stay in every language with one name. A recorded voice asked for a language it does not speak is stood in for by Zvonko for that stretch; an explicit change of language in a settings screen switches the voice to Zvonko. It goes on `beta` by the maintainer's decision, although `beta` takes fixes only, and is merged into `dev` and `lang-pl` afterwards. In order:

1. [x] Engine: names per language, the languages of a voice, Zvonko standing in: the commit "Voices by language: names per language, Zvonko stands in"
2. [x] C API: a voice's name in a language, whether it speaks it, the voice speaking now: the commit "C API: a voice's name in a language, what it speaks, who speaks now"
3. [x] CLI and Speech Dispatcher: the voices of each language with their names: the commit "CLI and Speech Dispatcher: voices by language"
4. [x] SAPI5: one token per voice and language ("Laprdus Krešimir - Croatian", 67 tokens), written by the driver's registration: the commit "SAPI5: one token per voice and language, written by the driver"
5. [x] Configurator: no voice choice (SAPI5 programs choose the voice by token): the commit "Configurator: no voice choice"
6. [x] NVDA: the voice list follows the Language setting at once: the commit "NVDA: the voice list follows the language"
7. [x] Android: the voice list follows the language; 67 system voices: the commit "Android: the voice list follows the language"
8. [x] Apple: the same (built by CI only): the commit "Apple: the voice list follows the language"
9. [x] Manuals and documents: the commit "Manuals and documents: voices by language"
10. [ ] The full local rebuild
11. [ ] Merge `beta` into `dev` and `dev` into `lang-pl`; Polish names, the recorded voices left out of Polish

Questions:
- With 13 to 18 tokens per language, which token does SAPI pick on a `<lang>` tag? Zvonko's are listed first and marked `VendorPreferred`; to be checked by hand after installing.

## The round of 2026-11-26

In the order the maintainer asked for:

1. [x] Slovenian clock times, the listener's second answers (I-1, I-2): b915469
2. [x] Croatian accents of the tester's 38 words (I-3): 3f91015
3. [x] Android: TalkBack's deleted character (I-4): e63237e
   - [ ] On the phone: install the debug APK, delete characters with TalkBack in a text field, and read in `SpeechRequestLog` what TalkBack sends (the phone was not connected on 2026-11-26)
4. [x] "šok" read "šokej": whole-word dictionary entries next to č, ć, đ, š, ž (I-5): 9a0852f
5. [x] MP3, MP4, MPEG4, ID3 never ordinals; `MP3 128 kbps` (I-6, I-7): 530a91e
6. [x] HSignal, ESignal (I-8): 3278496
7. [x] The full local rebuild of 3278496 (2026-11-26): dist/ for Windows and the legacy build, the NVDA add-on, the SAPI5 installer (both launched), the debug APK; every Python test of tests/nvda and tests/windows passed

## Later

- Rerunning `tools/formant/english_words.py` drops *control* from the English table shared by hr, sr and bs, because the Croatian lexicon now overrides it. Serbian and Bosnian would then read it on the first syllable too. Decide before the next rerun.

## Questions waiting for an answer

- **For the Slovenian listener (next round):**
  - `ob 8:00 do 9:00` is read "ob osmih do devete". Should it be "ob osmih do devetih", like `ob 8:30–9:00`?
  - Should "nič pet" also go after od, pred, po and med? Today `od 8:05` is "od osme in pet minut" and `pred 10:05` "pred deseto in pet minut". The maintainer asked to change only *do* for now.
  - `od 8:05 do 16:00` is read "od osmih in pet minut do šestnajstih".
- **For the maintainer:**
  - Croatian: four words follow the tester against HJP, each stressed one syllable after HJP's rising accent: instrumént (HJP instrùment), pauzíra (paùzīrām), pozícija (pòzīcija), umétanje (ùmetānje). Keep them, or ask the tester again?
  - Croatian: *kraj* is long now (HJP krȃj, the noun), also where it is the preposition, which HJP has short (krȁj kuće).
  - Croatian: *control* is stressed on its first syllable now, but its *c* is still read [ts] ("tsontrol"), as the English words keep the voices' letter sounds. Should it be "kontrol"?
  - Where was MP3 (or MP4, ID3) heard as an ordinal: which app, and what exact text?
  - ESignal: after the fix, is the stress on "si" right by ear?
